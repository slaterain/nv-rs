//! Combat threat tracking for Fallout AI: [`CombatThreat`], [`NiTMap`] (`unsigned int`,
//! `CombatThreat *`), [`CombatThreatMap`], and the shared `NiTMapBase::RemoveAt` body (`00405430`).
//!
//! Runs on both the main thread (`x87` 24-bit precision) and the AI linear task threads (53-bit
//! precision), so arithmetic uses the `x87` helpers on guest memory and register operands.

use super::FAMILY;
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::pathing::layout::StaticAvoidNode;
use crate::{
    animation, cell_refs, crt, dispatch, distant_terrain, draw_f, extra_data, forms, game_update,
    image, pathing, save, scene, slot_target,
};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};
use std::cmp::Ordering;

/// Vtable of `CombatThreatMap` (`NiTMap<unsigned int, CombatThreat *>` subclass).
const VTABLE_COMBAT_THREAT_MAP: u32 = 0x0108_e2e8;
/// Vtable of `NiTMap<unsigned int, CombatThreat *>`.
const VTABLE_NI_TMAP: u32 = 0x0108_e308;
/// Vtable of `NiTMapBase<NiTDefaultAllocator<CombatThreat *>, unsigned int, CombatThreat *>`.
const VTABLE_NI_TMAP_BASE: u32 = 0x0108_e328;

/// Word-keyed map vtable slots matched against already-native bodies before falling back to `vcall`.
const WORD_MAP_HASH: u32 = 0x006c_6a60;
const WORD_MAP_EQUAL: u32 = 0x006b_81d0;
const NOTHING_2: u32 = 0x0045_34f0;
const DELETE_MAP_ITEM: u32 = 0x0085_3240;

/// Global float/double constants and setting objects in static memory.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TWO_DOUBLE: u32 = 0x0101_1590;
const FLOAT_MAX_DOUBLE: u32 = 0x0102_31b0;
const AGE_LIMIT: u32 = 0x0102_6998;
const HALF: u32 = 0x0101_6248;
const FLOAT_MAX: u32 = 0x0108_e2b0;
const FLOAT_1024: u32 = 0x0102_36e0;
const ZERO_VECTOR: u32 = 0x011f_426c;

const SETTING_BOOL_DEBUG: u32 = 0x011f_1ba0;
const SETTING_SPEED_SCALE: u32 = 0x011c_f48c;
const SETTING_COST_SCALE: u32 = 0x011c_ef98;
const SETTING_FALLOFF_SCALE: u32 = 0x011c_e990;
const SETTING_MIN_DAMAGE: u32 = 0x011c_f3f0;
const SETTING_MIN_RADIUS: u32 = 0x011c_ea74;
const SETTING_WINDOW_CAP: u32 = 0x011c_eabc;
const SETTING_DEFAULT_END: u32 = 0x011c_f764;
const SETTING_SCORE_FLOOR: u32 = 0x011c_fbcc;

/// RTTI type descriptors for `CombatThreat::pThreat` and rigid-body resolution.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const RTTI_BHK_RIGID_BODY: u32 = 0x0126_81c0;

/// External non-native callees reached by address.
const TIME_STAMP_INIT: u32 = 0x0043_00a0;
const CURRENT_TIME: u32 = 0x0043_5dd0;
const TIME_STAMP_SET: u32 = 0x0043_5de0;
const TIME_STAMP_AGE: u32 = 0x0043_5e00;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const HAS_FORM_FLAG: u32 = 0x0044_4d00;
const UNITIZE_VECTOR: u32 = 0x0045_7910;
const GET_EXPLOSION_DAMAGE: u32 = 0x006a_78f0;
const SCALED_EXPLOSION_RADIUS: u32 = 0x0047_7900;
const FIND_RIGID_BODY_NODE: u32 = 0x004b_5260;
const SUB_OBJECT: u32 = 0x004f_d3c0;
const HAS_EXPLOSION_CAPABILITY: u32 = 0x004f_d360;
const SET_FORM_ID: u32 = 0x0053_7e90;
const RIGID_BODY_VELOCITY: u32 = 0x0056_0d50;
const FLOAT_REMAP: u32 = 0x0064_79a0;
const LOAD_READ: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48e0;
const LOAD_COUNT: u32 = 0x0086_4a60;
const SAVE_WRITE: u32 = 0x0086_5e50;
const SAVE_START_VARIABLE: u32 = 0x0086_5f20;
const SAVE_FINISH_VARIABLE: u32 = 0x0086_5ff0;
const ACTOR_PROCESS: u32 = 0x008a_7f80;
const AVOID_ARRAY_ADD: u32 = 0x0090_5450;
const CHECK_BASE_FORM: u32 = 0x0097_5300;
const PROCESS_BLOCKS_AVOID: u32 = 0x0099_89d0;
const THREAT_SET_UP: u32 = 0x009a_4690;
const THREAT_IN_WINDOW: u32 = 0x009a_4960;
const THREAT_WEIGHT: u32 = 0x009a_49b0;
const TIME_STAMP_SAVE: u32 = 0x009a_5f90;
const TIME_STAMP_LOAD: u32 = 0x009a_5ff0;
const NI_ALLOCATE_TABLE: u32 = 0x00aa_1070;
const NI_FREE_TABLE: u32 = 0x00aa_10f0;
const LOCK_INIT: u32 = 0x00aa_5fc0;
const LOCK_ENTER: u32 = 0x00aa_5ff0;
const LOCK_FOR_WRITE: u32 = 0x00aa_6060;
const LOCK_LEAVE: u32 = 0x00aa_62c0;
const UNLOCK_AFTER_WRITE: u32 = 0x00aa_62e0;

image! {
    /// `CombatThreat` (Xbox PDB), 0x30 bytes.
    pub struct CombatThreat / CombatThreatImage: 0x30 {
        0x00 p_threat: Ptr,
        0x04 radius: f32,
        0x08 start_time: u32,
        0x0c end_time: u32,
        0x10 damage: f32,
        0x14 debug_geometry: Ptr,
        0x18 cached_3d: Ptr,
        0x1c cached_rigid_body: Ptr,
        0x20 cached_velocity: Inline<NiPoint3> = NiPoint3Image,
        0x2c cached_velocity_stamp: u32,
    }

    /// `NiTMap<unsigned int, CombatThreat *>` layout (16 bytes).
    pub struct NiTMap / NiTMapImage: 0x10 {
        0x00 vtable: u32,
        0x04 hash_size: u32,
        0x08 hash_table: u32,
        0x0c count: u32,
    }

    /// `CombatThreatMap` (Xbox PDB): the map base followed by an 8-byte `BSReadWriteLock`.
    pub struct CombatThreatMap / CombatThreatMapImage: 0x18 {
        0x00 base: Inline<NiTMap> = NiTMapImage,
        0x10 lock: u64,
    }
}

fn copy_words3(e: &mut Engine, from: u32, to: u32) {
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}

fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let slot = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(slot)
}

fn current_time_bits(e: &mut Engine) -> u32 {
    e.call(CURRENT_TIME, &[]).f32().to_bits()
}

fn stamp_now(e: &mut Engine, field: u32) {
    let now = x87_quiet_bits(current_time_bits(e));
    e.with_stack(4, |e, stamp| {
        e.call(TIME_STAMP_SET, &args![stamp, now]);
        let word = e.mem.u32(stamp.addr());
        e.mem.set_u32(field, word);
    });
}

fn deadline_bits(e: &mut Engine, time: f32) -> u32 {
    if f64::from(time) < e.mem.f64(ZERO_DOUBLE) {
        x87_quiet_bits(time.to_bits())
    } else {
        let now = current_time_bits(e);
        x87_store32(x87_add(x87_load32(now), x87_m32(time.to_bits())))
    }
}

fn delete_when_bit0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

fn new_avoid_array(e: &mut Engine) -> Ptr {
    let mem = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x18u32));
    if mem != 0 {
        typed_call!(
            pathing::FAMILY,
            0x006e_3850,
            pathing::requests::avoid_array_derived_new(e, Ptr::new(mem))
        )
    } else {
        Ptr::NULL
    }
}

fn hash_bucket(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    match slot_target(e, this.addr(), 4) {
        WORD_MAP_HASH => typed_call!(
            pathing::FAMILY,
            0x006c_6a60,
            pathing::search::hash(e, this.cast(), key)
        ),
        _ => e.vcall(this.addr(), 4, &args![key]).u32(),
    }
}

fn keys_equal(e: &mut Engine, this: Ptr, key: u32, existing: u32) -> u8 {
    match slot_target(e, this.addr(), 8) {
        WORD_MAP_EQUAL => typed_call!(
            pathing::FAMILY,
            0x006b_81d0,
            pathing::search::keys_equal(e, this, key, existing)
        ),
        _ => e.vcall(this.addr(), 8, &args![key, existing]).u8(),
    }
}

fn release_map_item(e: &mut Engine, this: Ptr, node: u32) {
    let t = this.addr();
    match slot_target(e, t, 0x10) {
        NOTHING_2 => typed_call!(
            dispatch::FAMILY,
            0x0045_34f0,
            dispatch::refs::nothing_2(e, t, node)
        ),
        _ => {
            e.vcall(t, 0x10, &args![node]);
        }
    }
    match slot_target(e, t, 0x18) {
        DELETE_MAP_ITEM => typed_call!(
            save::FAMILY,
            0x0085_3240,
            save::references_map::delete_item(e, this, Ptr::new(node))
        ),
        _ => {
            e.vcall(t, 0x18, &args![node]);
        }
    }
    let count = e.mem.u32(t.wrapping_add(0xc));
    e.mem.set_u32(t.wrapping_add(0xc), count.wrapping_sub(1));
}

fn for_each_entry(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    clear_key: bool,
    mut body: impl FnMut(&mut Engine, u32, u32),
) {
    e.with_stack(12, |e, frame| {
        let pos = frame.addr();
        let key = pos.wrapping_add(4);
        let value = pos.wrapping_add(8);
        e.mem.set_u32(pos, first);
        while e.mem.u32(pos) != 0 {
            if clear_key {
                e.mem.set_u32(key, 0);
            }
            e.mem.set_u32(value, 0);
            typed_call!(
                pathing::FAMILY,
                0x006b_7f20,
                pathing::navmesh_info_map::map_step(
                    e,
                    this,
                    Ptr::new(pos),
                    Ptr::new(key),
                    Ptr::new(value),
                )
            );
            let v = e.mem.u32(value);
            body(e, key, v);
        }
    });
}

// Typed from 00405430
/// `NiTMapBase::RemoveAt` (`thiscall`, `RET 4`): unlinks the first matching node in `key`'s
/// bucket (slots `+4` and `+8`), clears and deletes it (slots `+0x10` and `+0x18`), decrements
/// `+0xC`, and returns whether an item was removed.
pub fn remove_at(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let t = this.addr();
    let index = hash_bucket(e, this, key);
    let table = e.mem.u32(t.wrapping_add(8));
    let bucket = table.wrapping_add(index.wrapping_mul(4));
    let node = e.mem.u32(bucket);
    if node == 0 {
        return false;
    }
    let head_key = e.mem.u32(node.wrapping_add(4));
    if keys_equal(e, this, key, head_key) != 0 {
        let table = e.mem.u32(t.wrapping_add(8));
        let next = e.mem.u32(node);
        e.mem
            .set_u32(table.wrapping_add(index.wrapping_mul(4)), next);
        release_map_item(e, this, node);
        return true;
    }
    let mut prev = node;
    let mut cur = e.mem.u32(prev);
    while cur != 0 {
        let cur_key = e.mem.u32(cur.wrapping_add(4));
        if keys_equal(e, this, key, cur_key) != 0 {
            break;
        }
        prev = cur;
        cur = e.mem.u32(cur);
    }
    if cur == 0 {
        return false;
    }
    let next = e.mem.u32(cur);
    e.mem.set_u32(prev, next);
    release_map_item(e, this, cur);
    true
}

// Typed from 009a44e0
/// `CombatThreat` constructor (`thiscall`, `RET 0x14`): initializes the subobjects, sets up the
/// threat (`009a4690`, flag 0), zeroes `+0x18`/`+0x1C` and `+0x20`, and stamps `+0x2C` with `-FLT_MAX`.
pub fn threat_construct(
    e: &mut Engine,
    this: Ptr<CombatThreat>,
    threat: Ptr,
    radius: f32,
    start_offset: f32,
    end_offset: f32,
    damage: f32,
) -> Ptr<CombatThreat> {
    e.call(
        TIME_STAMP_INIT,
        &args![this.byte_add(CombatThreat::start_time.off)],
    );
    e.call(
        TIME_STAMP_INIT,
        &args![this.byte_add(CombatThreat::end_time.off)],
    );
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(
            e,
            this.byte_add(CombatThreat::debug_geometry.off).cast(),
            Ptr::NULL
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.at(CombatThreat::cached_velocity).addr())
    );
    e.call(
        TIME_STAMP_INIT,
        &args![this.byte_add(CombatThreat::cached_velocity_stamp.off)],
    );
    e.call(
        THREAT_SET_UP,
        &args![
            this,
            threat,
            x87_quiet_bits(radius.to_bits()),
            x87_quiet_bits(start_offset.to_bits()),
            x87_quiet_bits(end_offset.to_bits()),
            x87_quiet_bits(damage.to_bits()),
            0u32
        ],
    );
    e.set(this, CombatThreat::cached_3d, Ptr::NULL);
    e.set(this, CombatThreat::cached_rigid_body, Ptr::NULL);
    copy_words3(
        e,
        ZERO_VECTOR,
        this.at(CombatThreat::cached_velocity).addr(),
    );
    let lowest = x87_quiet_bits(e.mem.u32(FLOAT_MAX)) ^ 0x8000_0000;
    let stamp = e.with_stack(4, |e, slot| {
        e.call(TIME_STAMP_SET, &args![slot, lowest]);
        e.mem.u32(slot.addr())
    });
    e.set(this, CombatThreat::cached_velocity_stamp, stamp);
    this
}

// Typed from 009a45e0
/// `CombatThreat` destructor body (`thiscall`): if `+0x14` holds an object whose `+0x18` word is
/// non-zero, calls slot `+0xE8` on that parent with the object, then releases `+0x14`.
pub fn threat_destruct(e: &mut Engine, this: Ptr<CombatThreat>) {
    let geometry = this.byte_add(CombatThreat::debug_geometry.off).addr();
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, geometry)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, geometry));
        if typed_call!(
            FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, Ptr::new(object))
        ) != 0
        {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, geometry));
            let parent = typed_call!(
                FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, Ptr::new(object))
            );
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, geometry));
            e.vcall(parent, 0xe8, &args![object]);
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(geometry))
    );
}

// Typed from 009a4710
/// `CombatThreat` score at `point` for `other` (`thiscall`, `RET 0x14`): zero if outside the time
/// window or beyond `reach`, otherwise `weight * (1 - d / reach^2)`.
pub fn threat_score(
    e: &mut Engine,
    this: Ptr<CombatThreat>,
    point: Ptr,
    other: Ptr,
    time: f32,
    extra: f32,
    fallback: f32,
) -> f32 {
    if f64::from(time).partial_cmp(&e.mem.f64(ZERO_DOUBLE)) != Some(Ordering::Less)
        && !e
            .call(
                THREAT_IN_WINDOW,
                &args![this, x87_quiet_bits(time.to_bits())],
            )
            .bool()
    {
        return 0.0;
    }
    let radius = e.get(this, CombatThreat::radius).to_bits();
    let reach = x87_store32(x87_add(x87_load32(radius), x87_m32(extra.to_bits())));
    let scale = setting_bits(e, SETTING_SPEED_SCALE);
    let limit = x87_store32(x87_mul(x87_load32(reach), x87_m32(scale)));
    let dist_sq = e.with_stack(0x70, |e, frame| {
        let at = |off: u32| frame.addr().wrapping_add(off);
        let velocity = at(0x00);
        typed_call!(
            FAMILY,
            0x009a_4a10,
            threat_linear_velocity(e, this, Ptr::new(velocity))
        );
        let length = x87_quiet_bits(e.call(UNITIZE_VECTOR, &args![velocity]).f32().to_bits());
        let scaled = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::new(velocity),
                Ptr::new(at(0x0c)),
                f32::from_bits(length)
            )
        );
        let half = f32::from_bits(x87_quiet_bits(e.mem.u32(HALF)));
        let offset = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(e, scaled, Ptr::new(at(0x18)), half)
        );
        let threat = e.get(this, CombatThreat::p_threat);
        let pos = e.vcall(threat.addr(), 0x1f4, &[]).u32();
        let predicted = Ptr::<NiPoint3>::new(at(0x24));
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, Ptr::new(pos), predicted, offset)
        );
        if f32::from_bits(limit) > f32::from_bits(length) {
            let delta = Ptr::<NiPoint3>::new(at(0x30));
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(e, predicted, delta, point.cast())
            );
            return x87_quiet_bits(
                typed_call!(
                    pathing::FAMILY,
                    0x004a_7290,
                    pathing::point::length_squared(e, delta)
                )
                .to_bits(),
            );
        }
        let slack = x87_quiet_bits(
            typed_call!(
                draw_f::FAMILY,
                0x0040_4010,
                draw_f::helpers::float_max(e, 0.0, 0.0)
            )
            .to_bits(),
        );
        let shortfall = x87_store32(x87_sub(
            x87_mul(x87_load32(length), x87_m32(slack)),
            x87_m32(reach),
        ));
        let moved = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::new(velocity),
                Ptr::new(at(0x48)),
                f32::from_bits(shortfall)
            )
        );
        let seg_start = Ptr::<NiPoint3>::new(at(0x3c));
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, predicted, seg_start, moved)
        );
        let double_reach = x87_mul(x87_load32(reach), e.mem.f64(TWO_DOUBLE));
        let falloff = setting_bits(e, SETTING_FALLOFF_SCALE);
        let seg_len = x87_store32(x87_add(
            x87_mul(
                x87_sub(x87_load32(falloff), x87_m32(slack)),
                x87_m32(length),
            ),
            double_reach,
        ));
        let seg_len_sq = x87_store32(x87_mul(x87_load32(seg_len), x87_m32(seg_len)));
        let seg_vec = Ptr::<NiPoint3>::new(at(0x54));
        typed_call!(
            pathing::FAMILY,
            0x004a_3760,
            pathing::point::scaled(e, seg_vec, f32::from_bits(seg_len), Ptr::new(velocity))
        );
        let rel = Ptr::<NiPoint3>::new(at(0x60));
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, point.cast(), rel, seg_start)
        );
        let dot = x87_quiet_bits(
            typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, rel.addr(), seg_vec.addr())
            )
            .to_bits(),
        );
        if f64::from(f32::from_bits(dot)) < e.mem.f64(ZERO_DOUBLE)
            || f32::from_bits(seg_len_sq) < f32::from_bits(dot)
        {
            return x87_quiet_bits(e.mem.u32(FLOAT_MAX));
        }
        let rel_sq = typed_call!(
            pathing::FAMILY,
            0x004a_7290,
            pathing::point::length_squared(e, rel)
        )
        .to_bits();
        let proj = x87_div(x87_mul(x87_load32(dot), x87_m32(dot)), x87_m32(seg_len_sq));
        x87_store32(x87_sub(x87_m32(rel_sq), proj))
    });
    let reach_sq = x87_mul(x87_load32(reach), x87_m32(reach));
    if f64::from(f32::from_bits(dist_sq)) < reach_sq {
        let weight = e
            .call(
                THREAT_WEIGHT,
                &args![this, other, x87_quiet_bits(fallback.to_bits())],
            )
            .f32()
            .to_bits();
        let reach_sq = x87_mul(x87_load32(reach), x87_m32(reach));
        let ratio = x87_div(x87_m32(dist_sq), reach_sq);
        let scaled = x87_mul(x87_m32(weight), x87_sub(1.0, ratio));
        return f32::from_bits(x87_store32(scaled));
    }
    0.0
}

// Typed from 009a4a10
/// `CombatThreat::GetThreatLinearVelocity` (`thiscall`, `RET 4`): returns cached velocity at
/// `+0x20` into `result` when younger than `01026998`, else queries character controller or cached
/// rigid body velocity, updates the cache and stamp (`+0x2C`), and copies it to `result`.
pub fn threat_linear_velocity(e: &mut Engine, this: Ptr<CombatThreat>, result: Ptr) -> Ptr {
    let cache = this.at(CombatThreat::cached_velocity).addr();
    let stamp = this
        .byte_add(CombatThreat::cached_velocity_stamp.off)
        .addr();
    let age = e.call(TIME_STAMP_AGE, &args![stamp]).f64();
    if age < e.mem.f64(AGE_LIMIT) {
        copy_words3(e, cache, result.addr());
        return result;
    }
    let threat = e.get(this, CombatThreat::p_threat);
    let obj = e.vcall(threat.addr(), 0x1d0, &[]).u32();
    if obj == 0 {
        stamp_now(e, stamp);
        copy_words3(e, ZERO_VECTOR, result.addr());
        return result;
    }
    let threat = e.get(this, CombatThreat::p_threat);
    if e.vcall(threat.addr(), 0x224, &[]).u8() != 0 {
        let reference = e.get(this, CombatThreat::p_threat);
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, reference)
        );
        if controller != 0 {
            typed_call!(
                scene::FAMILY,
                0x0066_ca00,
                scene::tree_contacts::character_velocity(e, Ptr::new(controller), cache)
            );
            stamp_now(e, stamp);
            copy_words3(e, cache, result.addr());
            return result;
        }
        if e.call(HAS_FORM_FLAG, &args![reference, 8u32]).u8() != 0 {
            copy_words3(e, ZERO_VECTOR, cache);
            stamp_now(e, stamp);
            copy_words3(e, cache, result.addr());
            return result;
        }
    }
    if e.get(this, CombatThreat::cached_3d).addr() != obj {
        e.set(this, CombatThreat::cached_3d, Ptr::new(obj));
        let cached = e.get(this, CombatThreat::cached_3d);
        let found = e.call(FIND_RIGID_BODY_NODE, &args![cached]).u32();
        if found != 0 {
            let collision = typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, Ptr::new(found))
            );
            if collision != 0 {
                let body = typed_call!(
                    dispatch::FAMILY,
                    0x0065_3270,
                    dispatch::scene::cast_if(e, RTTI_BHK_RIGID_BODY, collision)
                );
                e.set(this, CombatThreat::cached_rigid_body, Ptr::new(body));
            }
        }
    }
    let body = e.get(this, CombatThreat::cached_rigid_body);
    if !body.is_null() {
        e.call(RIGID_BODY_VELOCITY, &args![body, cache]);
    } else {
        copy_words3(e, ZERO_VECTOR, cache);
    }
    stamp_now(e, stamp);
    copy_words3(e, cache, result.addr());
    result
}

// Typed from 009a4c70
/// Builds a 0x24-byte `PathingAvoidNode` in `result` (`thiscall`, `RET 8`): point node (`006915d0`)
/// when speed falls short of `radius * setting 011cf48c`, else segment node (`009a4e30`).
pub fn threat_avoid_node(
    e: &mut Engine,
    this: Ptr<CombatThreat>,
    result: Ptr<StaticAvoidNode>,
    other: Ptr,
) -> Ptr<StaticAvoidNode> {
    e.with_stack(0x54, |e, frame| {
        let at = |off: u32| frame.addr().wrapping_add(off);
        let velocity = at(0x00);
        let predicted = Ptr::<NiPoint3>::new(at(0x0c));
        typed_call!(
            FAMILY,
            0x009a_4a10,
            threat_linear_velocity(e, this, Ptr::new(velocity))
        );
        let scale = setting_bits(e, SETTING_SPEED_SCALE);
        let radius = e.get(this, CombatThreat::radius).to_bits();
        let reach = x87_store32(x87_mul(x87_load32(radius), x87_m32(scale)));
        let weight = x87_quiet_bits(
            e.call(THREAT_WEIGHT, &args![this, other, 0.0f32])
                .f32()
                .to_bits(),
        );
        let length = x87_quiet_bits(e.call(UNITIZE_VECTOR, &args![velocity]).f32().to_bits());
        let scaled = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::new(velocity),
                Ptr::new(at(0x18)),
                f32::from_bits(length)
            )
        );
        let half = f32::from_bits(x87_quiet_bits(e.mem.u32(HALF)));
        let offset = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(e, scaled, Ptr::new(at(0x24)), half)
        );
        let threat = e.get(this, CombatThreat::p_threat);
        let pos = e.vcall(threat.addr(), 0x1f4, &[]).u32();
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, Ptr::new(pos), predicted, offset)
        );
        if f32::from_bits(reach) > f32::from_bits(length) {
            let cost_scale = setting_bits(e, SETTING_COST_SCALE);
            let cost = x87_store32(x87_mul(x87_load32(weight), x87_m32(cost_scale)));
            let rad = f32::from_bits(x87_quiet_bits(e.get(this, CombatThreat::radius).to_bits()));
            typed_call!(
                pathing::FAMILY,
                0x0069_15d0,
                pathing::navmesh::avoid_node_base_new(
                    e,
                    result,
                    predicted.cast(),
                    rad,
                    f32::from_bits(cost),
                )
            );
            return result;
        }
        let length = x87_quiet_bits(e.call(UNITIZE_VECTOR, &args![velocity]).f32().to_bits());
        let slack = x87_quiet_bits(
            typed_call!(
                draw_f::FAMILY,
                0x0040_4010,
                draw_f::helpers::float_max(e, 0.0, 0.0)
            )
            .to_bits(),
        );
        let radius = e.get(this, CombatThreat::radius).to_bits();
        let shortfall = x87_store32(x87_sub(
            x87_mul(x87_load32(length), x87_m32(slack)),
            x87_m32(radius),
        ));
        let moved = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::new(velocity),
                Ptr::new(at(0x3c)),
                f32::from_bits(shortfall)
            )
        );
        typed_call!(
            pathing::FAMILY,
            0x0063_c8a0,
            pathing::point::add_to(e, predicted, moved)
        );
        let radius = e.get(this, CombatThreat::radius).to_bits();
        let double_radius = x87_mul(x87_load32(radius), e.mem.f64(TWO_DOUBLE));
        let falloff = setting_bits(e, SETTING_FALLOFF_SCALE);
        let far_len = x87_store32(x87_add(
            x87_mul(
                x87_sub(x87_load32(falloff), x87_m32(slack)),
                x87_m32(length),
            ),
            double_radius,
        ));
        let beyond = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::new(velocity),
                Ptr::new(at(0x48)),
                f32::from_bits(far_len)
            )
        );
        let far = Ptr::<NiPoint3>::new(at(0x30));
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, predicted, far, beyond)
        );
        let cost_scale = setting_bits(e, SETTING_COST_SCALE);
        let cost = x87_store32(x87_mul(x87_load32(weight), x87_m32(cost_scale)));
        let rad = f32::from_bits(x87_quiet_bits(e.get(this, CombatThreat::radius).to_bits()));
        typed_call!(
            FAMILY,
            0x009a_4e30,
            avoid_node_segment_new(
                e,
                result.cast(),
                predicted.cast(),
                far.cast(),
                rad,
                f32::from_bits(cost)
            )
        );
        result
    })
}

// Typed from 009a4e30
/// Segment `PathingAvoidNode` constructor (`thiscall`, `RET 0x10`): copies `point1` and `point2`,
/// writes `radius` (`+0x18`), `cost` (`+0x1C`), and kind `1` (`+0x20`). Returns `this`.
pub fn avoid_node_segment_new(
    e: &mut Engine,
    this: Ptr,
    point1: Ptr,
    point2: Ptr,
    radius: f32,
    cost: f32,
) -> Ptr {
    copy_words3(e, point1.addr(), this.addr());
    copy_words3(e, point2.addr(), this.addr().wrapping_add(0xc));
    e.mem.set_u32(
        this.addr().wrapping_add(0x18),
        x87_quiet_bits(radius.to_bits()),
    );
    e.mem.set_u32(
        this.addr().wrapping_add(0x1c),
        x87_quiet_bits(cost.to_bits()),
    );
    e.mem.set_u32(this.addr().wrapping_add(0x20), 1);
    this
}

// Typed from 009a4e90
/// Serializes one `CombatThreat` (`thiscall`, `RET 4`): radius, start and end stamps, damage.
pub fn threat_save(e: &mut Engine, this: Ptr<CombatThreat>, buffer: Ptr) {
    e.call(
        SAVE_WRITE,
        &args![buffer, this.byte_add(CombatThreat::radius.off), 4u32, 0u32],
    );
    e.call(
        TIME_STAMP_SAVE,
        &args![this.byte_add(CombatThreat::start_time.off), buffer],
    );
    e.call(
        TIME_STAMP_SAVE,
        &args![this.byte_add(CombatThreat::end_time.off), buffer],
    );
    e.call(
        SAVE_WRITE,
        &args![buffer, this.byte_add(CombatThreat::damage.off), 4u32, 0u32],
    );
}

// Typed from 009a4ef0
/// Deserializes one `CombatThreat` (`thiscall`, `RET 4`): inverse of [`threat_save`].
pub fn threat_load(e: &mut Engine, this: Ptr<CombatThreat>, buffer: Ptr) {
    e.call(
        LOAD_READ,
        &args![buffer, this.byte_add(CombatThreat::radius.off), 4u32],
    );
    e.call(
        TIME_STAMP_LOAD,
        &args![this.byte_add(CombatThreat::start_time.off), buffer],
    );
    e.call(
        TIME_STAMP_LOAD,
        &args![this.byte_add(CombatThreat::end_time.off), buffer],
    );
    e.call(
        LOAD_READ,
        &args![buffer, this.byte_add(CombatThreat::damage.off), 4u32],
    );
}

// Typed from 009a4f40
/// Resolves `pThreat` (`+0x00`) from its loaded form ID (`thiscall`, `RET 4`) via `form_by_id` and
/// `__RTDynamicCast`, marking resolved references targeted (`00564db0`).
pub fn threat_resolve_form(e: &mut Engine, this: Ptr<CombatThreat>, _unused: u32) {
    let id = e.get(this, CombatThreat::p_threat).addr();
    let resolved = if id != 0 {
        let form = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, id)
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, form, 0, RTTI_TES_FORM, RTTI_TES_OBJECT_REFR, 0)
        )
    } else {
        0
    };
    e.set(this, CombatThreat::p_threat, Ptr::new(resolved));
    let stored = e.get(this, CombatThreat::p_threat).addr();
    if stored != 0 {
        typed_call!(
            cell_refs::FAMILY,
            0x0056_4db0,
            cell_refs::refr_lifecycle::set_targeted(e, stored, 1)
        );
    }
}

// Typed from 009a4fb0
/// `CombatThreatMap` constructor (`thiscall`): constructs the 0x25-bucket map base, sets the
/// `CombatThreatMap` vtable, and initializes the lock at `+0x10`. Returns `this`.
pub fn map_construct(e: &mut Engine, this: Ptr<CombatThreatMap>) -> Ptr<CombatThreatMap> {
    typed_call!(FAMILY, 0x009a_5d20, ni_tmap_construct(e, this.cast(), 0x25));
    e.mem.set_u32(this.addr(), VTABLE_COMBAT_THREAT_MAP);
    e.call(LOCK_INIT, &args![this.byte_add(CombatThreatMap::lock.off)]);
    this
}

// Typed from 009a5020
/// `CombatThreatMap::_scalar_deleting_destructor_` (`thiscall`, `RET 4`).
pub fn map_scalar_destruct(
    e: &mut Engine,
    this: Ptr<CombatThreatMap>,
    flags: u32,
) -> Ptr<CombatThreatMap> {
    typed_call!(FAMILY, 0x009a_5050, map_destruct(e, this));
    delete_when_bit0(e, this.cast(), flags).cast()
}

// Typed from 009a5050
/// `CombatThreatMap` destructor body (`thiscall`): sets vtable, frees all threats, tears down base.
pub fn map_destruct(e: &mut Engine, this: Ptr<CombatThreatMap>) {
    e.mem.set_u32(this.addr(), VTABLE_COMBAT_THREAT_MAP);
    typed_call!(FAMILY, 0x009a_5270, clear_threats(e, this));
    typed_call!(FAMILY, 0x009a_5df0, ni_tmap_destruct(e, this.cast()));
}

// Typed from 009a50b0
/// Removes every expired threat under write lock (`thiscall`). Empty map skips locking.
pub fn remove_expired(e: &mut Engine, this: Ptr<CombatThreatMap>) {
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    if first == 0 {
        return;
    }
    e.call(
        LOCK_FOR_WRITE,
        &args![this.byte_add(CombatThreatMap::lock.off)],
    );
    let now = f32::from_bits(x87_quiet_bits(current_time_bits(e)));
    for_each_entry(e, this.cast(), first, true, |e, key_slot, threat| {
        if threat != 0
            && typed_call!(
                FAMILY,
                0x009a_5170,
                threat_is_expired(e, Ptr::new(threat), now)
            )
        {
            typed_call!(
                FAMILY,
                0x009a_51b0,
                threat_scalar_destruct(e, Ptr::new(threat), 1)
            );
            let key = e.mem.u32(key_slot);
            typed_call!(FAMILY, 0x0040_5430, remove_at(e, this.cast(), key));
        }
    });
    e.call(
        UNLOCK_AFTER_WRITE,
        &args![this.byte_add(CombatThreatMap::lock.off)],
    );
}

// Typed from 009a5170
/// Whether `time` is strictly greater than `fEndTime` (`+0x0C`; `thiscall`, `RET 4`).
pub fn threat_is_expired(e: &mut Engine, this: Ptr<CombatThreat>, time: f32) -> bool {
    let end = typed_call!(
        pathing::FAMILY,
        0x006a_7f50,
        pathing::search::first_float(e, this.byte_add(CombatThreat::end_time.off).cast())
    );
    f64::from(time) > end
}

// Typed from 009a51b0
/// `CombatThreat::_scalar_deleting_destructor_` (`thiscall`, `RET 4`).
pub fn threat_scalar_destruct(
    e: &mut Engine,
    this: Ptr<CombatThreat>,
    flags: u32,
) -> Ptr<CombatThreat> {
    typed_call!(FAMILY, 0x009a_45e0, threat_destruct(e, this));
    delete_when_bit0(e, this.cast(), flags).cast()
}

// Typed from 009a51e0
/// Removes and destroys the threat entry for `reference` under write lock (`thiscall`, `RET 4`).
pub fn remove_threat(e: &mut Engine, this: Ptr<CombatThreatMap>, reference: Ptr) {
    e.call(
        LOCK_FOR_WRITE,
        &args![this.byte_add(CombatThreatMap::lock.off)],
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, this.cast(), key, slot.cast())
        ) != 0
        {
            let threat = e.mem.u32(slot.addr());
            if threat != 0 {
                typed_call!(
                    FAMILY,
                    0x009a_51b0,
                    threat_scalar_destruct(e, Ptr::new(threat), 1)
                );
            }
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            typed_call!(FAMILY, 0x0040_5430, remove_at(e, this.cast(), key));
        }
    });
    e.call(
        UNLOCK_AFTER_WRITE,
        &args![this.byte_add(CombatThreatMap::lock.off)],
    );
}

// Typed from 009a5270
/// Destroys every threat value in the map, then calls `NiTMapBase::RemoveAll` (`thiscall`).
pub fn clear_threats(e: &mut Engine, this: Ptr<CombatThreatMap>) {
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    for_each_entry(e, this.cast(), first, true, |e, _, threat| {
        if threat != 0 {
            typed_call!(
                FAMILY,
                0x009a_51b0,
                threat_scalar_destruct(e, Ptr::new(threat), 1)
            );
        }
    });
    e.call(MAP_REMOVE_ALL, &args![this]);
}

// Typed from 009a52f0
/// Adds a threat from `reference`'s base object when it passes form flag, value, remapped radius,
/// and duration checks (`thiscall`, `RET 4`).
pub fn add_threat_from_ref(e: &mut Engine, this: Ptr<CombatThreatMap>, reference: Ptr) {
    if e.call(HAS_FORM_FLAG, &args![reference, 1u32]).u8() != 0 {
        return;
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, reference.addr())
    );
    let sub = e.call(SUB_OBJECT, &args![base]).u32();
    if e.call(HAS_EXPLOSION_CAPABILITY, &args![base]).u8() == 0 || sub == 0 {
        return;
    }
    let raw_radius = x87_quiet_bits(e.call(SCALED_EXPLOSION_RADIUS, &args![sub]).f32().to_bits());
    let damage = x87_quiet_bits(e.call(GET_EXPLOSION_DAMAGE, &args![sub]).f32().to_bits());
    let floor = setting_bits(e, SETTING_MIN_DAMAGE);
    if matches!(
        f32::from_bits(floor).partial_cmp(&f32::from_bits(damage)),
        None | Some(Ordering::Greater)
    ) {
        return;
    }
    let floor_q = x87_quiet_bits(setting_bits(e, SETTING_MIN_DAMAGE));
    let radius = x87_quiet_bits(
        e.call(FLOAT_REMAP, &args![raw_radius, damage, floor_q])
            .f32()
            .to_bits(),
    );
    let min_radius = setting_bits(e, SETTING_MIN_RADIUS);
    if matches!(
        f32::from_bits(min_radius).partial_cmp(&f32::from_bits(radius)),
        None | Some(Ordering::Greater)
    ) {
        return;
    }
    let mut start_offset = 0.0f32.to_bits();
    let mut end_offset = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
    if e.call(CHECK_BASE_FORM, &args![base]).u8() != 0 {
        let dur = typed_call!(FAMILY, 0x009a_5480, reference_duration(e, reference));
        if f64::from(dur) == e.mem.f64(FLOAT_MAX_DOUBLE) {
            end_offset = x87_quiet_bits(setting_bits(e, SETTING_DEFAULT_END));
        } else {
            let dur = typed_call!(FAMILY, 0x009a_5480, reference_duration(e, reference)).to_bits();
            end_offset = x87_store32(x87_add(x87_load32(dur), e.mem.f64(ONE_DOUBLE)));
            let window_cap = setting_bits(e, SETTING_WINDOW_CAP);
            if f32::from_bits(window_cap) < f32::from_bits(end_offset) {
                let window_cap = setting_bits(e, SETTING_WINDOW_CAP);
                start_offset = x87_store32(x87_sub(x87_load32(end_offset), x87_m32(window_cap)));
            }
        }
    }
    if f64::from(f32::from_bits(end_offset)).partial_cmp(&e.mem.f64(ZERO_DOUBLE))
        != Some(Ordering::Greater)
    {
        return;
    }
    typed_call!(
        FAMILY,
        0x009a_5530,
        add_threat(
            e,
            this,
            reference,
            f32::from_bits(radius),
            f32::from_bits(start_offset),
            f32::from_bits(end_offset),
            f32::from_bits(damage),
        )
    );
}

// Typed from 009a5480
/// Float at `this + 0xE4`, quieted by `FLD` (`thiscall`).
pub fn reference_duration(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0xe4))))
}

// Typed from 009a54a0
/// Adds a threat for `reference` using `other`'s damage/radius (`thiscall`, `RET 0xC`).
pub fn add_threat_from_object(
    e: &mut Engine,
    this: Ptr<CombatThreatMap>,
    reference: Ptr,
    other: Ptr,
    extra: f32,
) {
    let damage = x87_quiet_bits(e.call(GET_EXPLOSION_DAMAGE, &args![other]).f32().to_bits());
    let floor = setting_bits(e, SETTING_MIN_DAMAGE);
    if matches!(
        f32::from_bits(floor).partial_cmp(&f32::from_bits(damage)),
        None | Some(Ordering::Greater)
    ) {
        return;
    }
    let raw_radius = x87_quiet_bits(
        e.call(SCALED_EXPLOSION_RADIUS, &args![other])
            .f32()
            .to_bits(),
    );
    let floor_q = x87_quiet_bits(setting_bits(e, SETTING_MIN_DAMAGE));
    let radius = x87_quiet_bits(
        e.call(FLOAT_REMAP, &args![raw_radius, damage, floor_q])
            .f32()
            .to_bits(),
    );
    typed_call!(
        FAMILY,
        0x009a_5530,
        add_threat(
            e,
            this,
            reference,
            f32::from_bits(radius),
            0.0,
            f32::from_bits(x87_quiet_bits(extra.to_bits())),
            f32::from_bits(damage),
        )
    );
}

// Typed from 009a5530
/// `CombatThreatMap::AddThreat` (`thiscall`, `RET 0x14`): locks for write, targets `reference`,
/// updates or inserts `CombatThreat`, and notifies debug handler if setting `011f1ba0` is true.
pub fn add_threat(
    e: &mut Engine,
    this: Ptr<CombatThreatMap>,
    reference: Ptr,
    radius: f32,
    start_offset: f32,
    end_offset: f32,
    damage: f32,
) {
    let r = x87_quiet_bits(radius.to_bits());
    let s = x87_quiet_bits(start_offset.to_bits());
    let end = x87_quiet_bits(end_offset.to_bits());
    let dmg = x87_quiet_bits(damage.to_bits());
    e.call(
        LOCK_FOR_WRITE,
        &args![this.byte_add(CombatThreatMap::lock.off)],
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0056_4db0,
        cell_refs::refr_lifecycle::set_targeted(e, reference.addr(), 1)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, this.cast(), key, slot.cast())
        ) != 0
        {
            let threat = e.mem.u32(slot.addr());
            e.call(
                THREAT_SET_UP,
                &args![threat, reference, r, s, end, dmg, 1u32],
            );
        } else {
            let mem = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x30));
            let threat = if !mem.is_null() {
                typed_call!(
                    FAMILY,
                    0x009a_44e0,
                    threat_construct(
                        e,
                        mem.cast(),
                        reference,
                        f32::from_bits(r),
                        f32::from_bits(s),
                        f32::from_bits(end),
                        f32::from_bits(dmg),
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), threat);
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            typed_call!(
                save::FAMILY,
                0x0084_4700,
                save::refs::set_at(e, this.cast(), key, threat)
            );
        }
        let flag = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, SETTING_BOOL_DEBUG)
        );
        if e.mem.u8(flag) != 0 {
            let threat = e.mem.u32(slot.addr());
            typed_call!(
                dispatch::FAMILY,
                0x0045_34f0,
                dispatch::refs::nothing_2(e, threat, 0)
            );
        }
    });
    e.call(
        UNLOCK_AFTER_WRITE,
        &args![this.byte_add(CombatThreatMap::lock.off)],
    );
}

// Typed from 009a5670
/// Sums scores (`009a4710`) over threats starting after `compare`, clamping above 1 (`thiscall`,
/// `RET 0x20`).
#[allow(clippy::too_many_arguments)]
pub fn total_threat_at(
    e: &mut Engine,
    this: Ptr<CombatThreatMap>,
    x: f32,
    y: f32,
    z: f32,
    other: Ptr,
    time: f32,
    extra: f32,
    compare: f32,
    fallback: f32,
) -> f32 {
    e.call(LOCK_ENTER, &args![this.byte_add(CombatThreatMap::lock.off)]);
    let mut total = 0.0f32.to_bits();
    let deadline = deadline_bits(e, time);
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    e.with_stack(0x30, |e, frame| {
        let at = |off: u32| frame.addr().wrapping_add(off);
        let (point, compare_slot) = (at(0), at(0x10));
        e.mem.set_f32(point, x);
        e.mem.set_f32(point.wrapping_add(4), y);
        e.mem.set_f32(point.wrapping_add(8), z);
        e.mem.set_f32(compare_slot, compare);
        let (pos, key, value, start) = (at(0x14), at(0x18), at(0x1c), at(0x20));
        e.mem.set_u32(pos, first);
        while e.mem.u32(pos) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            typed_call!(
                pathing::FAMILY,
                0x006b_7f20,
                pathing::navmesh_info_map::map_step(
                    e,
                    this.cast(),
                    Ptr::new(pos),
                    Ptr::new(key),
                    Ptr::new(value),
                )
            );
            let threat = Ptr::new(e.mem.u32(value));
            let start_ptr = typed_call!(
                FAMILY,
                0x009a_5780,
                threat_start_time(e, threat, Ptr::new(start))
            );
            let start_time = typed_call!(
                pathing::FAMILY,
                0x006a_7f50,
                pathing::search::first_float(e, start_ptr.cast())
            );
            let compare_time = typed_call!(
                pathing::FAMILY,
                0x006a_7f50,
                pathing::search::first_float(e, Ptr::new(compare_slot))
            );
            if compare_time >= start_time {
                continue;
            }
            let score = x87_quiet_bits(
                typed_call!(
                    FAMILY,
                    0x009a_4710,
                    threat_score(
                        e,
                        threat,
                        Ptr::new(point),
                        other,
                        f32::from_bits(deadline),
                        f32::from_bits(x87_quiet_bits(extra.to_bits())),
                        f32::from_bits(x87_quiet_bits(fallback.to_bits())),
                    )
                )
                .to_bits(),
            );
            total = x87_store32(x87_add(x87_load32(total), x87_m32(score)));
            if f64::from(f32::from_bits(total)) > e.mem.f64(ONE_DOUBLE) {
                total = 1.0f32.to_bits();
                break;
            }
        }
    });
    e.call(LOCK_LEAVE, &args![this.byte_add(CombatThreatMap::lock.off)]);
    f32::from_bits(total)
}

// Typed from 009a5780
/// Copies `+0x08` (`fStartTime`) into `result` and returns `result` (`thiscall`, `RET 4`).
pub fn threat_start_time(e: &mut Engine, this: Ptr<CombatThreat>, result: Ptr) -> Ptr {
    let word = e.get(this, CombatThreat::start_time);
    e.mem.set_u32(result.addr(), word);
    result
}

// Typed from 009a57a0
/// Builds a `BSSimpleArray` of `PathingAvoidNode` entries above `011cfbcc` (or the best threat if
/// none clears it), returning null if `other`'s process blocks avoidance (`thiscall`, `RET 0xC`).
pub fn avoid_nodes(
    e: &mut Engine,
    this: Ptr<CombatThreatMap>,
    point: Ptr,
    other: Ptr,
    time: f32,
) -> Ptr {
    let process = e.call(ACTOR_PROCESS, &args![other]).u32();
    if e.call(PROCESS_BLOCKS_AVOID, &args![process]).bool() {
        return Ptr::NULL;
    }
    let deadline = deadline_bits(e, time);
    let mut array = Ptr::NULL;
    let mut best = 0u32;
    let mut best_score = 0.0f32;
    e.call(LOCK_ENTER, &args![this.byte_add(CombatThreatMap::lock.off)]);
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    e.with_stack(0x40, |e, frame| {
        let at = |off: u32| frame.addr().wrapping_add(off);
        let (pos, key, value, node) = (at(0), at(4), at(8), at(0x10));
        e.mem.set_u32(pos, first);
        while e.mem.u32(pos) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            typed_call!(
                pathing::FAMILY,
                0x006b_7f20,
                pathing::navmesh_info_map::map_step(
                    e,
                    this.cast(),
                    Ptr::new(pos),
                    Ptr::new(key),
                    Ptr::new(value),
                )
            );
            let threat = Ptr::new(e.mem.u32(value));
            let limit = f32::from_bits(x87_quiet_bits(e.mem.u32(FLOAT_1024)));
            let score = f32::from_bits(x87_quiet_bits(
                typed_call!(
                    FAMILY,
                    0x009a_4710,
                    threat_score(
                        e,
                        threat,
                        point,
                        other,
                        f32::from_bits(deadline),
                        limit,
                        0.0
                    )
                )
                .to_bits(),
            ));
            if best_score < score {
                best_score = score;
                best = threat.addr();
            }
            let min = f32::from_bits(setting_bits(e, SETTING_SCORE_FLOOR));
            if min < score {
                if array.is_null() {
                    array = new_avoid_array(e);
                }
                let record = typed_call!(
                    FAMILY,
                    0x009a_4c70,
                    threat_avoid_node(e, threat, Ptr::new(node), other)
                );
                e.call(AVOID_ARRAY_ADD, &args![array, record]);
            }
        }
    });
    e.call(LOCK_LEAVE, &args![this.byte_add(CombatThreatMap::lock.off)]);
    if array.is_null() && best != 0 {
        array = new_avoid_array(e);
        e.with_stack(0x24, |e, node| {
            let record = typed_call!(
                FAMILY,
                0x009a_4c70,
                threat_avoid_node(e, Ptr::new(best), node.cast(), other)
            );
            e.call(AVOID_ARRAY_ADD, &args![array, record]);
        });
    }
    array
}

// Typed from 009a59e0
/// `CombatThreatMap::SaveGame` (`thiscall`, `RET 4`): writes each non-null threat under its form ID.
pub fn save_game(e: &mut Engine, this: Ptr<CombatThreatMap>, buffer: Ptr) {
    let mut count = 0u32;
    let start = e.call(SAVE_START_VARIABLE, &args![buffer]).u32();
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    for_each_entry(e, this.cast(), first, false, |e, key_slot, threat| {
        if threat != 0 {
            let key = e.mem.u32(key_slot);
            typed_call!(
                save::FAMILY,
                0x0086_5db0,
                save::refs::save_numeric_form_id(e, buffer, key, 0)
            );
            typed_call!(
                FAMILY,
                0x009a_4e90,
                threat_save(e, Ptr::new(threat), buffer)
            );
            count = count.wrapping_add(1);
        }
    });
    e.call(SAVE_FINISH_VARIABLE, &args![buffer, count, start]);
}

// Typed from 009a5a70
/// Reads saved threats from `buffer` into `this` (`thiscall`, `RET 4`), freeing zero-ID entries.
pub fn load_game(e: &mut Engine, this: Ptr<CombatThreatMap>, buffer: Ptr) {
    let count = e.call(LOAD_COUNT, &args![buffer]).u32();
    for _ in 0..count {
        let mem = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x30));
        let threat = if !mem.is_null() {
            typed_call!(FAMILY, 0x009a_5b90, threat_default_construct(e, mem.cast())).addr()
        } else {
            0
        };
        e.with_stack(4, |e, form_id| {
            e.call(LOAD_FORM_ID, &args![buffer, form_id]);
            let id = e.mem.u32(form_id.addr());
            e.call(SET_FORM_ID, &args![threat, id]);
            typed_call!(
                FAMILY,
                0x009a_4ef0,
                threat_load(e, Ptr::new(threat), buffer)
            );
            let id = e.mem.u32(form_id.addr());
            if id != 0 {
                typed_call!(
                    save::FAMILY,
                    0x0084_4700,
                    save::refs::set_at(e, this.cast(), id, threat)
                );
            } else if threat != 0 {
                typed_call!(
                    FAMILY,
                    0x009a_51b0,
                    threat_scalar_destruct(e, Ptr::new(threat), 1)
                );
            }
        });
    }
}

// Typed from 009a5b90
/// `CombatThreat` default constructor (`thiscall`): zeroes fields, clears stamps to 0, leaves
/// `+0x18`/`+0x1C` untouched. Returns `this`.
pub fn threat_default_construct(e: &mut Engine, this: Ptr<CombatThreat>) -> Ptr<CombatThreat> {
    e.set(this, CombatThreat::p_threat, Ptr::NULL);
    e.set(this, CombatThreat::radius, 0.0);
    e.call(
        TIME_STAMP_SET,
        &args![this.byte_add(CombatThreat::start_time.off), 0.0f32],
    );
    e.call(
        TIME_STAMP_SET,
        &args![this.byte_add(CombatThreat::end_time.off), 0.0f32],
    );
    e.set(this, CombatThreat::damage, 0.0);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(
            e,
            this.byte_add(CombatThreat::debug_geometry.off).cast(),
            Ptr::NULL
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.at(CombatThreat::cached_velocity).addr())
    );
    e.call(
        TIME_STAMP_INIT,
        &args![this.byte_add(CombatThreat::cached_velocity_stamp.off)],
    );
    this
}

// Typed from 009a5c40
/// `CombatThreatMap::InitLoadGame` (`thiscall`, `RET 4`): resolves each loaded threat and removes
/// unresolved entries.
pub fn init_load_game(e: &mut Engine, this: Ptr<CombatThreatMap>, argument: u32) {
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    for_each_entry(e, this.cast(), first, false, |e, key_slot, threat| {
        if threat != 0 {
            typed_call!(
                FAMILY,
                0x009a_4f40,
                threat_resolve_form(e, Ptr::new(threat), argument)
            );
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, threat)) == 0 {
                typed_call!(
                    FAMILY,
                    0x009a_51b0,
                    threat_scalar_destruct(e, Ptr::new(threat), 1)
                );
                let key = e.mem.u32(key_slot);
                typed_call!(FAMILY, 0x0040_5430, remove_at(e, this.cast(), key));
            }
        }
    });
}

// Typed from 009a5cd0
/// Calls `004534f0(threat, flag)` on every non-null threat in the map (`thiscall`, `RET 4`).
pub fn set_all_debug(e: &mut Engine, this: Ptr<CombatThreatMap>, flag: u32) {
    let first = typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, this.cast())
    );
    for_each_entry(e, this.cast(), first, false, |e, _, threat| {
        if threat != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0045_34f0,
                dispatch::refs::nothing_2(e, threat, flag)
            );
        }
    });
}

// Typed from 009a5d20
/// `NiTMap<unsigned int, CombatThreat *>` constructor (`thiscall`, `RET 4`).
pub fn ni_tmap_construct(e: &mut Engine, this: Ptr<NiTMap>, hash_size: u32) -> Ptr<NiTMap> {
    typed_call!(
        FAMILY,
        0x009a_5d80,
        ni_tmap_base_construct(e, this, hash_size)
    );
    e.set(this, NiTMap::vtable, VTABLE_NI_TMAP);
    this
}

// Typed from 009a5d50
/// `NiTMap<unsigned int, CombatThreat *>::_scalar_deleting_destructor_` (`thiscall`, `RET 4`).
pub fn ni_tmap_scalar_destruct(e: &mut Engine, this: Ptr<NiTMap>, flags: u32) -> Ptr<NiTMap> {
    typed_call!(FAMILY, 0x009a_5df0, ni_tmap_destruct(e, this));
    delete_when_bit0(e, this.cast(), flags).cast()
}

// Typed from 009a5d80
/// `NiTMapBase` constructor (`thiscall`, `RET 4`): sets vtable, hash size, count 0, and allocates
/// and zeroes the bucket array. Returns `this`.
pub fn ni_tmap_base_construct(e: &mut Engine, this: Ptr<NiTMap>, hash_size: u32) -> Ptr<NiTMap> {
    e.set(this, NiTMap::vtable, VTABLE_NI_TMAP_BASE);
    e.set(this, NiTMap::hash_size, hash_size);
    e.set(this, NiTMap::count, 0);
    let bytes = e.get(this, NiTMap::hash_size).wrapping_shl(2);
    let table = e.call(NI_ALLOCATE_TABLE, &args![bytes]).u32();
    e.set(this, NiTMap::hash_table, table);
    let bytes = e.get(this, NiTMap::hash_size).wrapping_shl(2);
    let table = e.get(this, NiTMap::hash_table);
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(table), 0, bytes)
    );
    this
}

// Typed from 009a5df0
/// `NiTMap` destructor body (`thiscall`): removes all items, then runs [`ni_tmap_base_destruct`].
pub fn ni_tmap_destruct(e: &mut Engine, this: Ptr<NiTMap>) {
    e.set(this, NiTMap::vtable, VTABLE_NI_TMAP);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x009a_5e50, ni_tmap_base_destruct(e, this));
}

// Typed from 009a5e50
/// `NiTMapBase` destructor body (`thiscall`): removes all items and frees `+0x08` (`00aa10f0`).
pub fn ni_tmap_base_destruct(e: &mut Engine, this: Ptr<NiTMap>) {
    e.set(this, NiTMap::vtable, VTABLE_NI_TMAP_BASE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.get(this, NiTMap::hash_table);
    e.call(NI_FREE_TABLE, &args![table]);
}

// Typed from 009a5e80
/// `NiTMapBase::_scalar_deleting_destructor_` (`thiscall`, `RET 4`).
pub fn ni_tmap_base_scalar_destruct(e: &mut Engine, this: Ptr<NiTMap>, flags: u32) -> Ptr<NiTMap> {
    typed_call!(FAMILY, 0x009a_5e50, ni_tmap_base_destruct(e, this));
    delete_when_bit0(e, this.cast(), flags).cast()
}
