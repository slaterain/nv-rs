//! `MagicCaster`'s explosions (the Xbox PDB unit `fallout/magic/magiccaster`, translated in
//! `magiccaster.rs`), native: `CheckWillKill`, `DoExplosion` with the phantom's body loop and the
//! actor explosion, the body impulse and the line-of-sight pick.
//!
//! **Native.** Calls into this family go through `typed_call!`; the Havok, node and setting
//! functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one; comparisons keep the exe's order.

// The exe compares against the x87 stack with negated compares on purpose: `!(a > b)` is
// true for a NaN too, as `FCOMPP` sets the flags.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::magic_caster::{actor_of, hkp_rigid_body_apply_linear_impulse};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `__RTDynamicCast` (cdecl: object, 0, source type, target type, 0).
/// RTTI type descriptors.
/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;

const EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
const AREA_FACTOR: u32 = 0x011d_15e0;
const ZERO: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;
const TWO: u32 = 0x0101_1590;
const THREE_QUARTERS: u32 = 0x0101_de30;
const EFFECT_ITEM_GET_MAGNITUDE: u32 = 0x0040_4390;
const EFFECT_ITEM_GET_DURATION: u32 = 0x0040_44d0;
const SETTING_BASE_COST: u32 = 0x0063_9b20;
const GET_MAGIC_EFFECT_COST: u32 = 0x0064_90b0;
const EXPLOSION_FORCE: u32 = 0x0064_9300;
const FORCE_LIMIT_SETTING: u32 = 0x011d_1884;
const FORCE_SCALE_SETTING: u32 = 0x011d_1b8c;

/// The phantom: `0056e4e0` / `0056d730` construct / destroy its info (0x20 bytes), the
/// `00416870` point setter, `00439e90` (`RET 8`, a sum into an out point), `004a3e00`
/// (`cdecl`: a four-float copy), `005dbe10` (the default layer), `00622290` (`RET 0xC`),
/// `bhkAabbPhantom::bhkAabbPhantom` (`0056e550`, `RET 4`) and its destructor (`00c9f530`),
/// `bhkWorldObject::Add` (`00c85810`, `RET 4`), `bhkPhantom::Remove` (`00c9f420`), the
/// proxy list's entry (`00629ab0`, `RET 4`) and its reference (`004b59f0`, `cdecl`).
const PHANTOM_INFO_CONSTRUCT: u32 = 0x0056_e4e0;
const PHANTOM_INFO_DESTRUCT: u32 = 0x0056_d730;
const POINT_SUM: u32 = 0x0043_9e90;
const VECTOR_COPY: u32 = 0x004a_3e00;
const DEFAULT_LAYER: u32 = 0x005d_be10;
const FILTER_INFO: u32 = 0x0062_2290;
const AABB_PHANTOM_CONSTRUCT: u32 = 0x0056_e550;
const AABB_PHANTOM_DESTRUCT: u32 = 0x00c9_f530;
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
const PHANTOM_REMOVE: u32 = 0x00c9_f420;
const PROXY_ENTRY: u32 = 0x0062_9ab0;
const ENTRY_REFERENCE: u32 = 0x004b_59f0;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;

/// `CheckWillKill`'s callees.
const EFFECT_LIST_IS_HOSTILE: u32 = 0x0040_5d80;
const ACTOR_HEALTH: u32 = 0x0056_8ad0;
const DURATION_PART: u32 = 0x0040_4010;
const DURATION_SCALE: u32 = 0x0040_ebd0;
const FOUR: u32 = 0x0101_e570;
const ADJUST_HEALTH_MODIFIER: u32 = 0x0088_08a0;
const ACTIVE_EFFECT_SETTING: u32 = 0x007d_f1d0;
const SETTING_USES_OWN_VALUE: u32 = 0x0040_3e80;
const SETTING_ACTOR_VALUE: u32 = 0x0058_6150;
const EFFECT_ITEM_ACTOR_VALUE: u32 = 0x0040_3ea0;
const ACTIVE_EFFECT_MAGNITUDE: u32 = 0x0049_5460;
const ACTIVE_EFFECT_DURATION: u32 = 0x007d_f1f0;

/// The list of a phantom's touched bodies: `004ae750` the character proxy, `0045c650` its
/// object list.
const CHARACTER_PROXY: u32 = 0x004a_e750;
const PROXY_LIST: u32 = 0x0045_c650;

/// `006310c0` (`thiscall`): a body's position; `00458620` (`cdecl`): a point copy;
/// `NiPoint3::UnitizeGetLength` (`00457910`, `ST0`); `004a51b0` (`RET 4`): a component's
/// address; `0045bb20` (`RET 8`): a scaled point into an out point; `004b4ea0` (`ST0`): the
/// body's mass; `005dbf20` (`RET 4`) and `00627920` (`RET 4`): the impulse scaled by it;
/// `hkpEntity::activate` (`00c9c1d0`); the settings `011d1884` (the force limit) and
/// `011d1b8c` (the force scale).
const BODY_POSITION: u32 = 0x0063_10c0;
const COPY_POINT: u32 = 0x0045_8620;
const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const POINT_COMPONENT: u32 = 0x004a_51b0;
const POINT_SCALED: u32 = 0x0045_bb20;
const BODY_MASS: u32 = 0x004b_4ea0;
const MASS_VECTOR: u32 = 0x005d_bf20;
const VECTOR_MULTIPLY: u32 = 0x0062_7920;
const HKP_ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;

/// `Actor::GetFatiguePercentage` (`00893530`, `ST0`), `ActorValueOwner::
/// GetClampedActorValue` (`0066ef20`, `RET 4`), the push threshold setting (`011d180c`), the
/// processes' push (slot +0x418), `00476a80` (a transform's constructor), `NiTransform::
/// InvertNonUniform` (`004b4880`, `RET 4`), `00524c40` (`RET 8`: a transformed point),
/// `005b6f70` (`cdecl`: a `bool`), `0055d520` (the actor's name), `00703c00` (`cdecl`, a
/// console print) and `"An explosion of %.1f mag..."` (`0107ad0c`).
const ACTOR_FATIGUE: u32 = 0x0089_3530;
const CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const PUSH_THRESHOLD_SETTING: u32 = 0x011d_180c;
const TRANSFORM_CONSTRUCT: u32 = 0x0047_6a80;
const INVERT_TRANSFORM: u32 = 0x004b_4880;
const TRANSFORM_POINT: u32 = 0x0052_4c40;
const NODE_TRANSFORM: u32 = 0x0046_1130;
const CONSOLE_ENABLED: u32 = 0x005b_6f70;
const ACTOR_NAME: u32 = 0x0055_d520;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const TEXT_EXPLOSION: u32 = 0x0107_ad0c;
const EXPLOSION_OFFSET: u32 = 0x011a_9478;

/// `bhkCollisionFilter::SetMultiLayerCollision` (`00c82870`, `cdecl`, three words), the pick
/// record (`004a3c20` constructs it, `004a3f70` filter, `004a3da0` from, `004a3eb0` to, `RET 4`
/// each), the filter word (`BGSChangeFlags::IsForcedChange` `008c71b0` as its constructor,
/// `004a39f0` layer, `0059ce80` group), the controller's group (`00819250`) and
/// `Actor::GetHeight` (`008853a0`).
const SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_SET_FILTER: u32 = 0x004a_3f70;
const PICK_SET_FROM: u32 = 0x004a_3da0;
const PICK_SET_TO: u32 = 0x004a_3eb0;
const FILTER_CONSTRUCT: u32 = 0x008c_71b0;
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
const CONTROLLER_GROUP: u32 = 0x0081_9250;
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const GET_HEIGHT: u32 = 0x0088_53a0;
const PARENT_CELL: u32 = 0x008d_6f30;

/// `_ftol2` (`00ec62c0`, `ST0` passed as an `f64`).
const FTOL: u32 = 0x00ec_62c0;

fn ftol(e: &mut Engine, value: f64) -> u32 {
    e.call(FTOL, &args![value]).u32()
}

fn point_words(e: &mut Engine, point: u32) -> [u32; 3] {
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

fn put_point(e: &mut Engine, point: u32, words: [u32; 3]) {
    for (i, word) in words.iter().enumerate() {
        let at = u32::try_from(i).expect("three words");
        e.mem.set_u32(point.wrapping_add(4 * at), *word);
    }
}

/// The `float` value of a setting (its address from `00403e20`), loaded (`FLD`).
fn setting_load(e: &mut Engine, setting: u32) -> f64 {
    let value = e.call(0x0040_3e20, &args![setting]).u32();
    x87_load32(e.mem.u32(value))
}

// Typed from 00817970
/// `MagicCaster::CheckWillKill` (Xbox PDB; `thiscall`, `RET 8`: a magic target, the spell):
/// for a hostile spell on an actor with 3D, adds up the health damage of the target's
/// active effects of that spell (actor value 0x10, setting flag 4 without flag 2: the
/// magnitude, times `0040ebd0(4.0, 00404010(0.0, duration))` with a duration), adjusts it
/// by difficulty (`008808a0` with the caster actor) and answers whether the actor's health
/// is at most that.
pub fn magic_caster_check_will_kill(e: &mut Engine, this: Ptr, target: u32, spell: u32) -> bool {
    if target == 0 || spell == 0 {
        return false;
    }
    if e.vcall(target, 4, &[]).u32() == 0 {
        return false;
    }
    let reference = e.vcall(target, 4, &[]).u32();
    if !e.vcall(reference, 0x100, &[]).bool() {
        return false;
    }
    let reference = e.vcall(target, 4, &[]).u32();
    if e.vcall(reference, 0x1d0, &[]).u32() == 0 {
        return false;
    }
    if !e
        .call(EFFECT_LIST_IS_HOSTILE, &args![spell.wrapping_add(0xc)])
        .bool()
    {
        return false;
    }
    let caster_actor = actor_of(e, this);
    let actor = e.vcall(target, 4, &[]).u32();
    let health = x87_store32(e.call(ACTOR_HEALTH, &args![actor]).f64());
    let mut node = e.vcall(target, 8, &[]).u32();
    let mut total = 0.0f32.to_bits();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(item);
        if effect != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect)) == spell
        {
            let setting = e.call(ACTIVE_EFFECT_SETTING, &args![effect]).u32();
            let value = if e.call(SETTING_USES_OWN_VALUE, &args![setting]).bool() {
                e.call(SETTING_ACTOR_VALUE, &args![setting]).u32()
            } else {
                let effect_item =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
                e.call(EFFECT_ITEM_ACTOR_VALUE, &args![effect_item]).u32()
            };
            if value == 0x10
                && e.call(SETTING_HAS_FLAG, &args![setting, 4u32]).bool()
                && !e.call(SETTING_HAS_FLAG, &args![setting, 2u32]).bool()
            {
                let mut damage = x87_store32(e.call(ACTIVE_EFFECT_MAGNITUDE, &args![effect]).f64());
                let duration = e.call(ACTIVE_EFFECT_DURATION, &args![effect]).f64();
                // FCOMP / TEST AH,0x41 / JNZ: on when above.
                if duration > e.mem.f64(ZERO) {
                    let duration =
                        x87_store32(e.call(ACTIVE_EFFECT_DURATION, &args![effect]).f64());
                    let part = x87_store32(e.call(DURATION_PART, &args![0.0f32, duration]).f64());
                    let four = x87_quiet_bits(e.mem.u32(FOUR));
                    let scale = x87_store32(e.call(DURATION_SCALE, &args![four, part]).f64());
                    damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(scale)));
                }
                total = x87_store32(x87_add(x87_load32(total), x87_m32(damage)));
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let negated = x87_store32(-x87_load32(total));
    let adjusted = e
        .call(ADJUST_HEALTH_MODIFIER, &args![actor, negated, caster_actor])
        .f64();
    let total = x87_store32(-adjusted);
    // FCOMPP (the health against the total) / TEST AH,0x41 / JP: true when below or equal.
    x87_load32(health) <= x87_load32(total)
}

// Typed from 00817b90
/// `MagicCaster::DoExplosion` (Xbox PDB; `thiscall`, `RET 0x24`: a point by value, the cell,
/// the spell, the effect item, the target list, effectiveness, scale). Only for an effect
/// whose setting has flag `0x20000000` and a radius (area times the setting at `011d15e0`
/// times the scale) above `0.0`: the cost (`006490b0`) of the scaled magnitude and duration;
/// an AABB phantom of half the radius around the point (layer 0x29) is added to the cell's
/// world and each body it touches gets [`fn_00818150`]; then each actor of the list (not the
/// caster actor, with 3D, within the radius, alive by slot +0x22C, not excluded) and the
/// player (likewise) that the effect would kill ([`magic_caster_check_will_kill`]) gets
/// [`magic_caster_explode_actor`] with the cost.
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_do_explosion(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    cell: u32,
    spell: u32,
    effect: u32,
    list: u32,
    effectiveness: f32,
    scale: f32,
) {
    let setting = e.call(EFFECT_ITEM_SETTING, &args![effect]).u32();
    if !e
        .call(SETTING_HAS_FLAG, &args![setting, 0x2000_0000u32])
        .bool()
    {
        return;
    }
    let area = e.call(EFFECT_ITEM_GET_AREA, &args![effect]).i32();
    let radius = x87_store32(x87_mul(
        x87_mul(setting_load(e, AREA_FACTOR), f64::from(area)),
        x87_m32(scale.to_bits()),
    ));
    // FCOMP / TEST AH,0x41 / JNZ: on when above.
    if !(x87_load32(radius) > e.mem.f64(ZERO)) {
        return;
    }
    let is_target =
        u32::from(typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect)) == 2);
    let magnitude = e.call(EFFECT_ITEM_GET_MAGNITUDE, &args![effect]).i32();
    let magnitude = ftol(
        e,
        x87_mul(f64::from(magnitude), x87_m32(effectiveness.to_bits())),
    );
    let duration = e.call(EFFECT_ITEM_GET_DURATION, &args![effect]).i32();
    let duration = ftol(
        e,
        x87_mul(f64::from(duration), x87_m32(effectiveness.to_bits())),
    );
    let area_words = e.call(EFFECT_ITEM_GET_AREA, &args![effect]).u32();
    let setting = e.call(EFFECT_ITEM_SETTING, &args![effect]).u32();
    let base_cost = x87_store32(e.call(SETTING_BASE_COST, &args![setting]).f64());
    let cost = x87_store32(
        e.call(
            GET_MAGIC_EFFECT_COST,
            &args![base_cost, area_words, duration, magnitude, is_target],
        )
        .f64(),
    );
    let half = x87_store32(x87_mul(x87_load32(radius), e.mem.f64(HALF)));
    e.with_stack(0x100, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x100 - offset);
        let point = at(0xf0);
        put_point(e, point, [x, y, z]);
        let info = at(0x80);
        e.call(PHANTOM_INFO_CONSTRUCT, &args![info]);
        let negative = x87_store32(-x87_load32(half));
        let corner = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x8c), negative, negative, negative)
        );
        let low = e.call(POINT_SUM, &args![point, at(0x98), corner]).u32();
        e.call(VECTOR_COPY, &args![at(0x60), low]);
        let positive = x87_quiet_bits(half);
        let corner = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0xa4), positive, positive, positive)
        );
        let high = e.call(POINT_SUM, &args![point, at(0xb0), corner]).u32();
        e.call(VECTOR_COPY, &args![at(0x50), high]);
        let layer = e.call(DEFAULT_LAYER, &[]).u32();
        let filter = e
            .call(FILTER_INFO, &args![at(0xb4), 0x29u32, layer, 0u32])
            .u32();
        let word = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filter));
        e.mem.set_u32(info, word);
        let phantom = at(0xcc);
        e.call(AABB_PHANTOM_CONSTRUCT, &args![phantom, info]);
        let world = e.call(CELL_HAVOK_WORLD, &args![cell]).u32();
        e.call(WORLD_OBJECT_ADD, &args![phantom, world]);
        let bodies = typed_call!(FAMILY, 0x0081_8110, fn_00818110(e, Ptr::new(phantom)));
        let mut index = 0i32;
        while index < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, bodies)) as i32 {
            let entry = e.call(PROXY_ENTRY, &args![bodies, index as u32]).u32();
            let item = e.mem.u32(entry);
            let body = e.call(ENTRY_REFERENCE, &args![item]).u32();
            if body != 0 {
                typed_call!(
                    FAMILY,
                    0x0081_8150,
                    fn_00818150(e, this, body, x, y, z, effect, f32::from_bits(cost))
                );
            }
            index = index.wrapping_add(1);
        }
        e.call(PHANTOM_REMOVE, &args![phantom]);
        let caster_actor = actor_of(e, this);
        let mut node = list;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            let actor = if e.vcall(reference, 0x100, &[]).bool() {
                reference
            } else {
                0
            };
            if actor != 0 && actor != caster_actor && e.vcall(actor, 0x1d0, &[]).u32() != 0 {
                explode_if_killed(e, this, actor, point, radius, spell, x, y, z, effect, cost);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let player = e.mem.u32(PLAYER);
        if player != 0 && player != caster_actor && e.vcall(player, 0x1d0, &[]).u32() != 0 {
            explode_if_killed(e, this, player, point, radius, spell, x, y, z, effect, cost);
        }
        e.call(AABB_PHANTOM_DESTRUCT, &args![phantom]);
        e.call(PHANTOM_INFO_DESTRUCT, &args![info]);
    });
}

/// [`magic_caster_do_explosion`]'s test and explosion of one actor.
#[allow(clippy::too_many_arguments)]
fn explode_if_killed(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    point: u32,
    radius: u32,
    spell: u32,
    x: u32,
    y: u32,
    z: u32,
    effect: u32,
    cost: u32,
) {
    let distance = x87_store32(e.call(DISTANCE_TO_POINT, &args![actor, point]).f64());
    // FCOMPP (the radius against the distance) / TEST AH,1 / JNZ: on when not below.
    if !(x87_load32(radius) >= x87_load32(distance)) {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    if e.call(ACTOR_EXCLUDED, &args![actor]).bool() {
        return;
    }
    let target = if actor != 0 {
        actor.wrapping_add(0x94)
    } else {
        0
    };
    if typed_call!(
        FAMILY,
        0x0081_7970,
        magic_caster_check_will_kill(e, this, target, spell)
    ) {
        typed_call!(
            FAMILY,
            0x0081_8310,
            magic_caster_explode_actor(e, this, actor, x, y, z, effect, f32::from_bits(cost))
        );
    }
}

/// `00572380` (`RET 4`, `ST0`): the reference's distance to a point; `008ace90`
/// (`thiscall`): a `bool` of the actor that excludes it.
const DISTANCE_TO_POINT: u32 = 0x0057_2380;
const ACTOR_EXCLUDED: u32 = 0x008a_ce90;

// Typed from 00818110
/// Unnamed in the engine map (`thiscall`): the list of the bodies the phantom's character
/// proxy (`004ae750`) touches (`0045c650`), or null without a proxy.
pub fn fn_00818110(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = e.call(CHARACTER_PROXY, &args![this]).u32();
    if proxy != 0 {
        e.call(PROXY_LIST, &args![proxy]).u32()
    } else {
        0
    }
}

/// The force of an explosion (`00649300` with the cost and the area truncated) on
/// something at `distance`, the three other words given; lowered to the setting at
/// `011d1884`.
fn explosion_force(e: &mut Engine, effect: u32, cost: f32, distance: u32, rest: [u32; 3]) -> u32 {
    let area = e.call(EFFECT_ITEM_GET_AREA, &args![effect]).i32();
    let factor = setting_load(e, AREA_FACTOR);
    let area = ftol(e, x87_mul(factor, f64::from(area)));
    let cost = ftol(e, x87_load32(cost.to_bits()));
    x87_store32(
        e.call(
            EXPLOSION_FORCE,
            &args![cost, area, distance, rest[0], rest[1], rest[2]],
        )
        .f64(),
    )
}

/// Lowers the force to the setting at `011d1884` when that is below it.
fn limit_force(e: &mut Engine, force: u32) -> u32 {
    let limit = setting_load(e, FORCE_LIMIT_SETTING);
    // FCOMPP (the limit against the force) / TEST AH,5 / JP: lowered when the limit is below.
    if limit < x87_load32(force) {
        let value = e.call(0x0040_3e20, &args![FORCE_LIMIT_SETTING]).u32();
        x87_quiet_bits(e.mem.u32(value))
    } else {
        force
    }
}

// Typed from 00818150
/// Unnamed in the engine map (`thiscall`, `RET 0x18`: a rigid body, a point by value, the
/// effect item, the cost): pushes the body away from the point: the force (`00649300` with
/// the cost, the area, the distance, 0, 0, `0.0`), when above `0.0`, limited (`011d1884`)
/// and scaled (`011d1b8c`), along the unit direction lifted by `0.5`, times the body's mass,
/// applied as a linear impulse after activating the body.
#[allow(clippy::too_many_arguments)]
pub fn fn_00818150(
    e: &mut Engine,
    _this: Ptr,
    body: u32,
    x: u32,
    y: u32,
    z: u32,
    effect: u32,
    cost: f32,
) {
    e.with_stack(0x80, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x80 - offset);
        let point = at(0x7c);
        put_point(e, point, [x, y, z]);
        let position = at(0x14);
        let direction = at(0x20);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        let source = e.call(BODY_POSITION, &args![body]).u32();
        e.call(COPY_POINT, &args![position, source]);
        e.call(POINT_DIFFERENCE, &args![position, direction, point]);
        let distance = x87_store32(e.call(UNITIZE_GET_LENGTH, &args![direction]).f64());
        let mut force = explosion_force(e, effect, cost, x87_quiet_bits(distance), [0, 0, 0]);
        // FCOMP / TEST AH,0x41 / JNZ: on when above.
        if !(x87_load32(force) > e.mem.f64(ZERO)) {
            return;
        }
        force = limit_force(e, force);
        let scale_value = e.call(0x0040_3e20, &args![FORCE_SCALE_SETTING]).u32();
        force = x87_store32(x87_mul(x87_load32(force), x87_m32(e.mem.u32(scale_value))));
        let component = e.call(POINT_COMPONENT, &args![direction, 2u32]).u32();
        let lifted = x87_store32(x87_add(x87_load32(e.mem.u32(component)), e.mem.f64(HALF)));
        e.mem.set_u32(component, lifted);
        let scaled = at(0x44);
        e.call(
            POINT_SCALED,
            &args![direction, scaled, x87_quiet_bits(force)],
        );
        let impulse = at(0x60);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, impulse));
        e.call(VECTOR_COPY, &args![impulse, scaled]);
        let mass = x87_store32(e.call(BODY_MASS, &args![body]).f64());
        let factor = at(0x70);
        e.call(MASS_VECTOR, &args![factor, mass]);
        e.call(VECTOR_MULTIPLY, &args![impulse, factor]);
        e.call(HKP_ENTITY_ACTIVATE, &args![body]);
        typed_call!(
            FAMILY,
            0x0081_82d0,
            hkp_rigid_body_apply_linear_impulse(e, Ptr::new(body), impulse)
        );
    });
}

// Typed from 00818310
/// `MagicCaster::ExplodeActor` (Xbox PDB; `thiscall`, `RET 0x18`: the actor, a point by
/// value, the effect item, the cost). The force (`00649300` with the cost, the area, the
/// distance from the point to the actor's position raised by 0.75 of its height, actor
/// values 0xA and 0xB, the fatigue), limited (`011d1884`): beyond the setting at `011d180c`
/// the actor's process pushes it (slot +0x418); otherwise, above `0.0` and with an actor
/// caster, the actor's slot +0x478 knocks it down (the caster, `2.0 * force`, `0.0`, and the
/// default point and the explosion offset, both moved into the caster's node space when it
/// has a node). A force above `0.0` is printed to the console when it is enabled.
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_explode_actor(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    x: u32,
    y: u32,
    z: u32,
    effect: u32,
    cost: f32,
) {
    e.with_stack(0xc0, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0xc0 - offset);
        let point = at(0xb8);
        put_point(e, point, [x, y, z]);
        let top = e.vcall(actor, 0x1dc, &args![at(0x84)]).u32();
        let bottom = e.vcall(actor, 0x1d8, &args![at(0x90)]).u32();
        let height = x87_store32(x87_sub(
            x87_load32(e.mem.u32(top.wrapping_add(8))),
            x87_m32(e.mem.u32(bottom.wrapping_add(8))),
        ));
        let position = at(0x24);
        let source = e.vcall(actor, 0x1f4, &[]).u32();
        let words = point_words(e, source);
        put_point(e, position, words);
        let raised = x87_store32(x87_add(
            x87_mul(x87_load32(height), e.mem.f64(THREE_QUARTERS)),
            x87_m32(e.mem.u32(position.wrapping_add(8))),
        ));
        e.mem.set_u32(position.wrapping_add(8), raised);
        let difference = at(0x0c);
        e.call(POINT_DIFFERENCE, &args![position, difference, point]);
        let distance = x87_store32(e.call(POINT_LENGTH, &args![difference]).f64());
        let fatigue = x87_store32(e.call(ACTOR_FATIGUE, &args![actor]).f64());
        let value_b = e
            .call(
                CLAMPED_ACTOR_VALUE,
                &args![actor.wrapping_add(0xa4), 0xbu32],
            )
            .u32();
        let value_a = e
            .call(
                CLAMPED_ACTOR_VALUE,
                &args![actor.wrapping_add(0xa4), 0xau32],
            )
            .u32();
        let mut force = explosion_force(
            e,
            effect,
            cost,
            x87_quiet_bits(distance),
            [value_a, value_b, fatigue],
        );
        force = limit_force(e, force);
        let threshold = setting_load(e, PUSH_THRESHOLD_SETTING);
        // FCOMPP (the threshold against the force) / TEST AH,5 / JP: pushed when the
        // threshold is below.
        if threshold < x87_load32(force) {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(
                process,
                0x418,
                &args![actor, x, y, z, x87_quiet_bits(force)],
            );
        } else if x87_load32(force) > e.mem.f64(ZERO) {
            let caster_actor = actor_of(e, this);
            if caster_actor != 0 {
                let offset = at(0x40);
                let origin = at(0x34);
                let words = point_words(e, EXPLOSION_OFFSET);
                put_point(e, offset, words);
                let words = point_words(e, DEFAULT_POINT);
                put_point(e, origin, words);
                let node = e.vcall(caster_actor, 0x1d0, &[]).u32();
                if node != 0 {
                    let transform = at(0x78);
                    e.call(TRANSFORM_CONSTRUCT, &args![transform]);
                    let own = e.call(NODE_TRANSFORM, &args![node]).u32();
                    e.call(INVERT_TRANSFORM, &args![own, transform]);
                    let moved = e
                        .call(TRANSFORM_POINT, &args![transform, at(0x9c), point])
                        .u32();
                    let words = point_words(e, moved);
                    put_point(e, offset, words);
                    let moved = e
                        .call(TRANSFORM_POINT, &args![transform, at(0xa8), position])
                        .u32();
                    let words = point_words(e, moved);
                    put_point(e, origin, words);
                }
                let push = x87_store32(x87_mul(x87_load32(force), e.mem.f64(TWO)));
                e.vcall(
                    actor,
                    0x478,
                    &args![caster_actor, push, 0.0f32, origin, offset],
                );
            }
        }
        if x87_load32(force) > e.mem.f64(ZERO) && e.call(CONSOLE_ENABLED, &[]).bool() {
            let name = e.call(ACTOR_NAME, &args![actor]).u32();
            let value = x87_load32(force);
            e.call(CONSOLE_PRINT, &args![TEXT_EXPLOSION, value, name]);
        }
    });
}

// Typed from 008190d0
/// `MagicCaster::RunExplosionLOSPick` (Xbox PDB; `thiscall`, `RET 0x10`: a point by value,
/// the actor): false without an actor or its cell's world. Sets layer 0x27's collision
/// (`00c82870(0x27, 0x26206, 0)`), and picks from the point to the actor's position raised
/// by half its height with a filter of layer 0x27 and the actor's controller group (or the
/// default); true when the world's pick (slot +0xC8) hits nothing.
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_run_explosion_los_pick(
    e: &mut Engine,
    _this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    actor: u32,
) -> bool {
    if actor == 0 {
        return false;
    }
    let world = if e.call(PARENT_CELL, &args![actor]).u32() != 0 {
        let cell = e.call(PARENT_CELL, &args![actor]).u32();
        e.call(CELL_HAVOK_WORLD, &args![cell]).u32()
    } else {
        0
    };
    if world == 0 {
        return false;
    }
    e.call(
        SET_MULTI_LAYER_COLLISION,
        &args![0x27u32, 0x0002_6206u32, 0u32],
    );
    e.with_stack(0x100, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x100 - offset);
        let point = at(0xe0);
        put_point(e, point, [x, y, z]);
        let target = at(0x20);
        let source = e.vcall(actor, 0x1f4, &[]).u32();
        let words = point_words(e, source);
        put_point(e, target, words);
        let height = e.call(GET_HEIGHT, &args![actor]).f64();
        let raised = x87_store32(x87_add(
            x87_mul(height, e.mem.f64(HALF)),
            x87_m32(e.mem.u32(target.wrapping_add(8))),
        ));
        e.mem.set_u32(target.wrapping_add(8), raised);
        let pick = at(0xd0);
        let filter = at(0xd4);
        e.call(PICK_CONSTRUCT, &args![pick]);
        e.call(FILTER_CONSTRUCT, &args![filter, 0u32]);
        e.call(FILTER_SET_LAYER, &args![filter, 0x27u32]);
        let group = if e.call(GET_CHAR_CONTROLLER, &args![actor]).u32() != 0 {
            let controller = e.call(GET_CHAR_CONTROLLER, &args![actor]).u32();
            e.call(CONTROLLER_GROUP, &args![controller]).u32()
        } else {
            e.call(DEFAULT_LAYER, &[]).u32()
        };
        e.call(FILTER_SET_GROUP, &args![filter, group]);
        let word = e.mem.u32(filter);
        e.call(PICK_SET_FILTER, &args![pick, word]);
        e.call(PICK_SET_FROM, &args![pick, point]);
        e.call(PICK_SET_TO, &args![pick, target]);
        !e.vcall(world, 0xc8, &args![pick]).bool()
    })
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_7970, magic_caster_check_will_kill(Ptr, u32, u32) -> bool),
        entry!(
            0x0081_7b90,
            magic_caster_do_explosion(Ptr, u32, u32, u32, u32, u32, u32, u32, f32, f32)
        ),
        entry!(0x0081_8110, fn_00818110(Ptr) -> u32),
        entry!(0x0081_8150, fn_00818150(Ptr, u32, u32, u32, u32, u32, f32)),
        entry!(
            0x0081_8310,
            magic_caster_explode_actor(Ptr, u32, u32, u32, u32, u32, f32)
        ),
        entry!(
            0x0081_90d0,
            magic_caster_run_explosion_los_pick(Ptr, u32, u32, u32, u32) -> bool
        ),
    ]
}
