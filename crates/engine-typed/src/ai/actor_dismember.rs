//! The actors' dismemberment (`Actor`, its Xbox PDB source unit, `008b3d70` to `008b51b0`): the
//! ray test between two points that finds what a shot passes through, `Actor::
//! GetHitLocationForNode` (which of the process's 15 limb slots holds a node), the model of a
//! destroyed body part, the body part's flag and byte getters, the pick of the body parts a hit
//! dismembers, `Actor::Dismember` and `Actor::ScriptDismember`.
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls
//! (`Actor::Dismember` from the pick and the script's, the body part getters, the loose limb
//! piece (`008b52a0`, [`super::actor_limbs`]), the node's parent,
//! the AI task manager's thread test and its global object); the other families' typed functions
//! are typed calls too (the leaves, the base form, the parent cell, the setting readers, the
//! reference's 3D and the character proxy, the points' difference, scale and havok copy, the
//! transforms' constructor, product and inverse, the bone's translation and scale, the RTTI cast,
//! the hit's flag setter). Every other callee stays a call by address, the random draws (`00487f50`) among them, and every slot is called through the
//! slot, as the exe calls them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The points' floats are moved (the arguments copied word for word, the exe's constants pushed
//! through `FLD`/`FSTP`, so a signalling NaN comes out quieted). Two floats are computed: the
//! effect count's scale (the part's factor times the actor's scale, an x87 `FMUL` at the running
//! thread's precision, stored as a float) and the script's doubled actor value (an x87 `FADD`,
//! stored as a float), each pushed as the exe pushes it.

use super::{actor_alert, actor_frame, actor_limbs, actor_update, word_as, FAMILY};
use crate::{
    ai_queries, animation, crt, dispatch, extra_data, game_update, magic, multibound, pathing,
    scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The actor's process (+0x68) and its actor value owner (`MagicTarget`, +0xa4).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
/// The exe's float constants: the ray's length 512.0 (`010231a0`), the share of it the ray starts
/// before the second point (`01016248`) and the second test's radius (`0102226c`).
const RAY_LENGTH: u32 = 0x0102_31a0;
const RAY_BACK_SHARE: u32 = 0x0101_6248;
const RAY_RADIUS: u32 = 0x0102_226c;
/// The `ModelLoader` instance (`ModelLoader::LoadFile`'s `this`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The RTTI descriptors of the humanoid creature cast (`TESForm` to the creature class).
const CAST_SOURCE: u32 = 0x0118_46e8;
const CAST_TARGET: u32 = 0x0118_3a00;
/// The byte setting that stops humanoid creatures (and actors whose slot 0x218 answers true)
/// being dismembered, and the one that makes `Actor::Dismember` look at the asked part only.
const BLOCK_SETTING: u32 = 0x011d_f7f8;
const SINGLE_PART_SETTING: u32 = 0x011d_f858;
/// The dismemberments made this frame and the setting that limits them.
const COUNTER: u32 = 0x011e_077c;
const LIMIT_SETTING: u32 = 0x011e_0a10;
/// The pick's settings: the head's chance, the first part's and the other parts' limits, the
/// roll's bound and the rolled part's limit.
const LIMB_CHANCE_SETTING: u32 = 0x011c_f18c;
const FIRST_PART_SETTING: u32 = 0x011c_e188;
const OTHER_PART_SETTING: u32 = 0x011c_fe90;
const ROLL_SETTING: u32 = 0x011c_e2b4;
const ROLLED_PART_SETTING: u32 = 0x011c_ee3c;
/// The source `Actor::Dismember` takes for a hit of kind 0x2d.
const KIND_2D_SOURCE: u32 = 0x011c_a278;
/// The head's actor value, which the pick treats apart.
const HEAD_VALUE: i32 = 0x1a;

/// The base form (`004181e0`, the extra data family's).
fn base_form(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
}

/// The actor's body part data (slot 0x180 of its base form).
fn body_part_data(e: &mut Engine, actor: u32) -> u32 {
    let form = base_form(e, actor);
    e.vcall(form, 0x180, &[]).u32()
}

/// The parent cell (`008d6f30`, the AI queries family's).
fn parent_cell(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    )
}

/// The body part data's part of `index` (`BGSBodyPartData::GetBodyPart`, `005e50f0`).
fn body_part(e: &mut Engine, body_parts: u32, index: u32) -> u32 {
    e.call(0x005e_50f0, &args![body_parts, index]).u32()
}

/// The body part's actor value (`005e5190`, a signed byte).
fn part_value(e: &mut Engine, part: u32) -> i32 {
    i32::from(e.call(0x005e_5190, &args![part]).u8() as i8)
}

/// The hit's flag test (`0058cba0`).
fn hit_flag(e: &mut Engine, hit: u32, mask: u32) -> bool {
    e.call(0x0058_cba0, &args![hit, mask]).bool()
}

/// A byte setting's value (`00408d60`, the game update family's, then its byte).
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, setting)
    );
    e.mem.u8(at)
}

/// An integer setting's value (`0043d4d0`, the multibound family's, then its word).
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.u32(at)
}

/// Whether the dismemberment is blocked: a humanoid creature (the base form cast, `005fbf20`) or an
/// actor whose slot 0x218 answers true, while the byte setting at `011df7f8` is set.
fn blocked(e: &mut Engine, actor: u32) -> bool {
    let form = base_form(e, actor);
    let cast = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0, CAST_SOURCE, CAST_TARGET, 0)
    );
    let humanoid = cast != 0 && e.call(0x005f_bf20, &args![cast]).bool();
    (humanoid || e.vcall(actor, 0x218, &[]).bool()) && setting_byte(e, BLOCK_SETTING) != 0
}

// Typed from 008b3d70
/// The ray test between two points (`thiscall(actor, first x, y, z, second x, y, z)`, `RET 0x18`):
/// with the actor's 3D (`0043fcd0`), a ray of the length at `010231a0` along the normalised
/// direction from the first point to the second (`00439ef0`, `00525340`), starting the share at
/// `01016248` of it before the second point (`0045bb20` twice), is cast (`008cfbc0`). When it finds
/// nothing, a second test around the second point (`006240d0`, its havok copy `004a3e00`,
/// `008a50f0`, the radius at `0102226c` through `008a50d0`, `00c806b0`) gives a hit whose character
/// proxy's (`004ae750`) owner (`004b5a20`) gives the object (`0044ddc0`). The answer is the found
/// object's slot 0xc, or 0. The locals are one 0x80-byte block (the copies of the points, the
/// direction, its scaled and halved copies, the start, the length, the query and the point's copy).
#[allow(clippy::too_many_arguments)]
pub fn ray_hit_value(
    e: &mut Engine,
    this: Ptr,
    first_x: f32,
    first_y: f32,
    first_z: f32,
    second_x: f32,
    second_y: f32,
    second_z: f32,
) -> u32 {
    let world = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    )
    .addr();
    e.with_stack(0x80, |e, block| {
        let first = block.addr();
        let second = first + 0x0c;
        let direction = first + 0x18;
        let scaled = first + 0x24;
        let halved = first + 0x30;
        let start = first + 0x3c;
        let length = first + 0x48;
        let query = first + 0x50;
        let point_copy = first + 0x70;
        for (at, value) in [
            (first, first_x),
            (first + 4, first_y),
            (first + 8, first_z),
            (second, second_x),
            (second + 4, second_y),
            (second + 8, second_z),
        ] {
            e.mem.set_u32(at, value.to_bits());
        }
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(second), Ptr::new(direction), Ptr::new(first))
        );
        e.call(0x0052_5340, &args![direction]);
        let segment = x87_quiet_bits(e.mem.u32(RAY_LENGTH));
        e.mem.set_u32(length, segment);
        let product = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::new(direction),
                Ptr::new(scaled),
                f32::from_bits(segment)
            )
        );
        let share = x87_quiet_bits(e.mem.u32(RAY_BACK_SHARE));
        let back = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(e, product, Ptr::new(halved), f32::from_bits(share))
        );
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(second), Ptr::new(start), back)
        );
        let mut ray = vec![world];
        ray.extend((0..3).map(|word| e.mem.u32(start + 4 * word)));
        ray.extend((0..3).map(|word| e.mem.u32(direction + 4 * word)));
        ray.extend([length, 0]);
        let mut found = e.call(0x008c_fbc0, &ray).u32();
        if found == 0 {
            e.call(0x0062_40d0, &args![query]);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point_copy));
            typed_call!(
                dispatch::FAMILY,
                0x004a_3e00,
                dispatch::math::havok_vector(e, Ptr::new(point_copy), Ptr::new(second))
            );
            typed_call!(
                FAMILY,
                0x008a_50f0,
                actor_alert::copy_xyz_from(e, word_as(query), word_as(point_copy))
            );
            let radius = x87_quiet_bits(e.mem.u32(RAY_RADIUS));
            typed_call!(
                FAMILY,
                0x008a_50d0,
                actor_alert::set_lane_3(e, word_as(query), word_as(radius))
            );
            let hit = e.call(0x00c8_06b0, &args![world, query, 0u32]).u32();
            if hit != 0 {
                let proxy = typed_call!(
                    dispatch::FAMILY,
                    0x004a_e750,
                    dispatch::scene::character_proxy(e, Ptr::new(hit))
                );
                let owner = e.call(0x004b_5a20, &args![proxy]).u32();
                if owner != 0 {
                    found = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner));
                }
            }
        }
        if found != 0 {
            e.vcall(found, 0xc, &[]).u32()
        } else {
            0
        }
    })
}

// Typed from 008b3ef0
/// `Actor::GetHitLocationForNode` (`thiscall(actor, node)`, `RET 4`): which of the process's 15
/// limb slots (its slot 0x6d0 of the index) holds `node` or one of its parents (`009611e0`),
/// walking up to the actor's own 3D (slot 0x1d0); 0xe when a parent is the process's slot-0x190
/// answer for the actor's slot-0x1e8 key; -1 when nothing matches, or without a node or process.
pub fn hit_location_for_node(e: &mut Engine, this: Ptr, node: u32) -> i32 {
    let actor = this.addr();
    if node == 0 || e.mem.u32(actor + PROCESS) == 0 {
        return -1;
    }
    let stop = e.vcall(actor, 0x1d0, &[]).u32();
    let key = e.vcall(actor, 0x1e8, &[]).u32();
    let process = e.mem.u32(actor + PROCESS);
    let target = e.vcall(process, 0x190, &args![key]).u32();
    let mut current = node;
    while current != 0 && current != stop {
        let parent = typed_call!(
            FAMILY,
            0x0096_11e0,
            actor_frame::word_at_18(e, Ptr::new(current))
        );
        if parent == target {
            return 0xe;
        }
        for index in 0..0xf_u32 {
            let process = e.mem.u32(actor + PROCESS);
            if e.vcall(process, 0x6d0, &args![index]).u32() == current {
                return index as i32;
            }
        }
        current = typed_call!(
            FAMILY,
            0x0096_11e0,
            actor_frame::word_at_18(e, Ptr::new(current))
        );
    }
    -1
}

// Typed from 008b3fe0
/// The model of a destroyed body part (`thiscall(actor, part index, reference, impact, effects)`):
/// the part of the actor's body part data, when the actor has a parent cell and the part has flag
/// 0x08. With `spawn_effects`: the part's explosion (`005e3fa0`, through `009ac9c0` with the
/// impact's point at +0x24 and the reference's rotation, `00461130`), and with an effect object
/// (+0x68) and a count (+0x66) that object's `004fa6f0` with the actor's scale (`00567400`) times
/// the part's factor (`009b0bd0`). With a model path (`005d8a70`, `0048cee0`) and a reference, the
/// model is loaded (`00447080`), cloned (`00a5d2c0`) and placed at the inverse of the actor's 3D's
/// transform (`008b42e0`) times the reference's (`0062c250`), scaled by `009b88c0`, then released
/// (`0045a5e0`). The answer is the clone, or 0.
pub fn spawn_part_model(
    e: &mut Engine,
    this: Ptr,
    part_index: u32,
    reference: u32,
    impact: u32,
    spawn_effects: bool,
) -> u32 {
    let actor = this.addr();
    let body_parts = body_part_data(e, actor);
    if body_parts == 0 || parent_cell(e, actor) == 0 {
        return 0;
    }
    let part = body_part(e, body_parts, part_index);
    if part == 0 || !typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part))) {
        return 0;
    }
    if spawn_effects {
        if e.call(0x005e_3fa0, &args![part]).u32() != 0 {
            let source = e.call(0x0046_1130, &args![reference]).u32();
            let matrix: Vec<u32> = (0..9).map(|word| e.mem.u32(source + 4 * word)).collect();
            let impact_point: Vec<u32> = (0..3)
                .map(|word| e.mem.u32(impact + 0x24 + 4 * word))
                .collect();
            let place = parent_cell(e, actor);
            let explosion = e.call(0x005e_3fa0, &args![part]).u32();
            let mut words = vec![explosion, 0, 0, place];
            words.extend(impact_point);
            words.extend(matrix);
            e.call(0x009a_c9c0, &words);
        }
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, part));
        if object != 0 && typed_call!(FAMILY, 0x008b_4380, part_byte_66(e, Ptr::new(part))) != 0 {
            let scale = e.call(0x0056_7400, &args![actor]).f64();
            let factor = e.call(0x009b_0bd0, &args![part]).f64();
            let value = x87_quiet_bits(x87_store32(x87_mul(factor, scale)));
            let count = u32::from(typed_call!(
                FAMILY,
                0x008b_4380,
                part_byte_66(e, Ptr::new(part))
            ));
            let place = parent_cell(e, actor);
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, part));
            e.call(
                0x004f_a6f0,
                &args![object, place, impact + 0x24, count, value],
            );
        }
    }
    let path_owner = e.call(0x005d_8a70, &args![part]).u32();
    if e.call(0x0048_cee0, &args![path_owner]).u32() == 0 || reference == 0 {
        return 0;
    }
    let path_owner = e.call(0x005d_8a70, &args![part]).u32();
    let path = e.vcall(path_owner, 0x14, &[]).u32();
    let loader = e.mem.u32(MODEL_LOADER);
    let model = e
        .call(
            0x0044_7080,
            &args![loader, path, 0u32, 1u32, 0u32, 0u32, 0u32],
        )
        .u32();
    let mut clone = 0;
    if model != 0 {
        clone = e.with_stack(0x100, |e, block| {
            let first_transform = block.addr();
            let second_transform = first_transform + 0x40;
            let scratch = first_transform + 0x80;
            let cloning = first_transform + 0xc0;
            e.call(0x004a_d050, &args![cloning, 1.0f32]);
            let clone = e.call(0x00a5_d2c0, &args![model, cloning]).u32();
            for transform in [first_transform, second_transform] {
                typed_call!(
                    dispatch::FAMILY,
                    0x0047_6a80,
                    dispatch::math::transform_new(e, Ptr::new(transform))
                );
            }
            let owner = e.vcall(actor, 0x1d0, &[]).u32();
            let owner_transform = e.call(0x0046_1130, &args![owner]).u32();
            typed_call!(
                scene::FAMILY,
                0x008b_42e0,
                scene::skin::transform_inverse(
                    e,
                    Ptr::new(owner_transform),
                    Ptr::new(first_transform)
                )
            );
            let reference_transform = e.call(0x0046_1130, &args![reference]).u32();
            let composed = typed_call!(
                dispatch::FAMILY,
                0x0062_c250,
                dispatch::math::compose(
                    e,
                    Ptr::new(first_transform),
                    Ptr::new(scratch),
                    Ptr::new(reference_transform)
                )
            )
            .addr();
            for word in 0..13 {
                let value = e.mem.u32(composed + 4 * word);
                e.mem.set_u32(second_transform + 4 * word, value);
            }
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(
                    e,
                    Ptr::new(clone),
                    Ptr::new(second_transform + 0x24)
                )
            );
            e.call(0x0043_fa80, &args![clone, second_transform]);
            let tracked = x87_store32(e.call(0x009b_88c0, &args![part]).f64());
            typed_call!(
                animation::FAMILY,
                0x0044_0490,
                animation::bone::set_scale(e, Ptr::new(clone), f32::from_bits(tracked))
            );
            e.call(0x004a_d270, &args![cloning]);
            clone
        });
    }
    let path_owner = e.call(0x005d_8a70, &args![part]).u32();
    let path = e.vcall(path_owner, 0x14, &[]).u32();
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(0x0045_a5e0, &args![loader, path]);
    clone
}

// Typed from 008b4360
/// The body part's flag 0x08 of its byte +0x60 (`thiscall(part)`, `AL`): the part can be severed.
pub fn part_flag_08(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x60) & 0x08 != 0
}

// Typed from 008b4380
/// The body part's byte +0x66 (`thiscall(part)`, `AL`): its effect count.
pub fn part_byte_66(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x66)
}

// Typed from 008b4cd0
/// The body part's flag 0x40 of its byte +0x60 (`thiscall(part)`, `AL`).
pub fn part_flag_40(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x60) & 0x40 != 0
}

// Typed from 008b4cf0
/// The body part's byte +0x65 (`thiscall(part)`, `AL`): its chance, compared with 100.
pub fn part_byte_65(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x65)
}

// Typed from 008b5190
/// The body part's flag 0x01 of its byte +0x60 (`thiscall(part)`, `AL`).
pub fn part_flag_01(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x60) & 0x01 != 0
}

/// The frame offsets (from the frame pointer) of the pick's four 7-entry arrays, side by side in
/// the exe's frame: one entry past an array's end is the next one's first (or a gap word), so
/// they are kept as one frame of words.
const PICK_PARTS: i32 = -0x20;
const PICK_VALUES: i32 = -0x7c;
const PICK_CHANCES: i32 = -0x5c;
const PICK_LIMITS: i32 = -0x40;

/// The word of the pick's frame of `entry` in the array at `base`.
fn pick_index(base: i32, entry: u32) -> usize {
    ((0xdc + base + 4 * entry as i32) / 4) as usize
}

/// One entry of the pick: body part, actor value, chance and limit.
fn pick_push(frame: &mut [u32; 0x37], count: u32, entry: [u32; 4]) {
    frame[pick_index(PICK_PARTS, count)] = entry[0];
    frame[pick_index(PICK_VALUES, count)] = entry[1];
    frame[pick_index(PICK_CHANCES, count)] = entry[2];
    frame[pick_index(PICK_LIMITS, count)] = entry[3];
}

/// The pick's test of a body part: flags 0x08 and 0x40 and a chance of at least 100.
fn severable(e: &mut Engine, part: u32) -> bool {
    typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part)))
        && typed_call!(FAMILY, 0x008b_4cd0, part_flag_40(e, Ptr::new(part)))
        && typed_call!(FAMILY, 0x008b_4cf0, part_byte_65(e, Ptr::new(part))) >= 100
}

/// A random draw (`00487f50`) modulo 100.
fn roll(e: &mut Engine) -> u32 {
    e.call(0x0048_7f50, &[]).u32() % 100
}

// Typed from 008b43a0
/// The pick of the body parts a hit dismembers (`thiscall(actor, hit, first, second)`): nothing
/// when dismemberment is blocked, without body part data or a hit, or when this frame's count at
/// `011e077c` has reached the setting at `011e0a10` (otherwise it counts one up). Up to 7 entries
/// (part, actor value, chance, limit) are collected: with an attacker whose actor value 0x37 is
/// positive, from the hit's body part (+0x10) and the actor values of index 0 to 6 (`0066ec10`,
/// `005e5130`, the actor's slot-8 value, rolls at `00487f50`), the head kept for last when rolled;
/// else from the part list of the hit's +8 when its slot 0x220 answers true (`009b1720`); else
/// from the hit's body part alone. `Actor::Dismember` is called for each entry (the head's with
/// the hit's flag 0x40 set around the call when rolled and not already set), or once with -1 for
/// the part and the value without one.
pub fn dismember_for_hit(e: &mut Engine, this: Ptr, hit: u32, first_extra: u32, second_extra: u32) {
    let actor = this.addr();
    if blocked(e, actor) {
        return;
    }
    let body_parts = body_part_data(e, actor);
    if body_parts == 0 || hit == 0 {
        return;
    }
    let limit = setting_value(e, LIMIT_SETTING) as i32;
    if e.mem.u32(COUNTER) as i32 >= limit {
        return;
    }
    let counter = e.mem.u32(COUNTER);
    e.mem.set_u32(COUNTER, counter.wrapping_add(1));

    let value_owner = actor + VALUE_OWNER;
    let mut frame = [0u32; 0x37];
    for entry in 0..7 {
        frame[pick_index(PICK_PARTS, entry)] = u32::MAX;
        frame[pick_index(PICK_VALUES, entry)] = u32::MAX;
        frame[pick_index(PICK_CHANCES, entry)] = 0;
        frame[pick_index(PICK_LIMITS, entry)] = 0;
    }
    let mut count: u32 = 0;
    let mut rolled = false;
    let attacker = e.mem.u32(hit);
    let list_owner = e.mem.u32(hit + 8);
    let hit_part = e.mem.u32(hit + 0x10);

    let strong = attacker != 0 && e.vcall(attacker + VALUE_OWNER, 8, &args![0x37u32]).i32() > 0;
    if strong {
        let part = body_part(e, body_parts, hit_part);
        e.vcall(value_owner, 8, &args![HEAD_VALUE as u32]);
        let mut chosen_value: i32 = -1;
        let mut forced_part: u32 = u32::MAX;
        if part != 0 {
            let flag_set = hit_flag(e, hit, 0x40);
            let part_severable = (flag_set
                && typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part))))
                || severable(e, part);
            if part_value(e, part) == HEAD_VALUE {
                let take = part_severable
                    || (typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part)))
                        && roll(e) < setting_value(e, LIMB_CHANCE_SETTING));
                if take {
                    forced_part = e.call(0x005e_5300, &args![part]).u32();
                    rolled = true;
                }
            } else if count == 0 {
                chosen_value = part_value(e, part);
                let limit = if part_severable {
                    100
                } else {
                    setting_value(e, FIRST_PART_SETTING)
                };
                pick_push(
                    &mut frame,
                    count,
                    [hit_part, chosen_value as u32, 100, limit],
                );
                count += 1;
            }
        }
        let mut index: u32 = 0;
        while index < 7 && count < 7 {
            let value = e.call(0x0066_ec10, &args![4u32, index & 0xff]).u32() as i32;
            if value != chosen_value && value != -1 && value != HEAD_VALUE {
                let part = e.call(0x005e_5130, &args![body_parts, value as u32]).u32();
                if part != 0 {
                    let part_severable = hit_flag(e, hit, 0x40) || severable(e, part);
                    let current = e.vcall(value_owner, 8, &args![value as u32]).i32();
                    if current <= 0 {
                        let chosen = e.call(0x005e_5300, &args![part]).u32();
                        let limit = if part_severable {
                            100
                        } else {
                            setting_value(e, OTHER_PART_SETTING)
                        };
                        pick_push(&mut frame, count, [chosen, value as u32, 100, limit]);
                        count += 1;
                    } else if part_severable || rolled || roll(e) <= setting_value(e, ROLL_SETTING)
                    {
                        let chosen = e.call(0x005e_5300, &args![part]).u32();
                        let limit = if part_severable {
                            100
                        } else {
                            setting_value(e, ROLLED_PART_SETTING)
                        };
                        pick_push(&mut frame, count, [chosen, value as u32, 100, limit]);
                        count += 1;
                    }
                }
            }
            index += 1;
        }
        if rolled && forced_part != u32::MAX {
            pick_push(
                &mut frame,
                count,
                [forced_part, HEAD_VALUE as u32, 100, 100],
            );
            count += 1;
        }
    } else if list_owner != 0 && e.vcall(list_owner, 0x220, &[]).bool() {
        let mut node = e.call(0x009b_1720, &args![list_owner, actor]).u32();
        while node != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            && count < 7
        {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            let key = e.mem.u32(entry);
            let part = body_part(e, body_parts, key);
            if part != 0 && e.mem.u32(entry) != 0 {
                let chosen = e.mem.u32(entry);
                let value = part_value(e, part);
                frame[pick_index(PICK_PARTS, count)] = chosen;
                frame[pick_index(PICK_VALUES, count)] = value as u32;
                count += 1;
            }
        }
    } else {
        let part = body_part(e, body_parts, hit_part);
        let part_severable = part != 0 && severable(e, part);
        if part != 0 && (part_severable || hit_part != 0) {
            let value = part_value(e, part);
            if value != -1 && e.vcall(value_owner, 8, &args![value as u32]).i32() <= 0 {
                frame[pick_index(PICK_PARTS, count)] = hit_part;
                frame[pick_index(PICK_VALUES, count)] = value as u32;
                count += 1;
            }
        }
    }

    if count == 0 {
        typed_call!(
            FAMILY,
            0x008b_4d10,
            dismember(
                e,
                this,
                hit,
                -1,
                u32::MAX,
                first_extra,
                second_extra,
                0,
                0,
                0
            )
        );
    }
    for entry in 0..count {
        let part = frame[pick_index(PICK_PARTS, entry)];
        let value = frame[pick_index(PICK_VALUES, entry)];
        if part == u32::MAX || value == u32::MAX {
            continue;
        }
        let chance = frame[pick_index(PICK_CHANCES, entry)];
        let limit = frame[pick_index(PICK_LIMITS, entry)];
        let call = |e: &mut Engine| {
            typed_call!(
                FAMILY,
                0x008b_4d10,
                dismember(
                    e,
                    this,
                    hit,
                    value as i32,
                    part,
                    first_extra,
                    second_extra,
                    chance,
                    limit,
                    u8::from(rolled)
                )
            );
        };
        if rolled && value == HEAD_VALUE as u32 && !hit_flag(e, hit, 0x40) {
            typed_call!(
                magic::FAMILY,
                0x0040_7e00,
                magic::effect_setting::set_flags(e, Ptr::new(hit), 0x40, true)
            );
            call(e);
            typed_call!(
                magic::FAMILY,
                0x0040_7e00,
                magic::effect_setting::set_flags(e, Ptr::new(hit), 0x40, false)
            );
        } else {
            call(e);
        }
    }
}

// Typed from 008b4d10
/// `Actor::Dismember` (Xbox PDB; `thiscall(actor, hit, actor value, part index, first, second,
/// chance, limit, rolled)`): nothing when dismemberment is blocked. An actor value outside 0x19 to
/// 0x1f only marks the hit's part (or `part_index` without a hit) with -1 (`00572fc0`). Otherwise
/// nothing for a part already dismembered (`00573090`), an essential actor (`0087f3d0`) or one whose
/// slot 0x1a0 says so. The part's flags and chance decide the two outcome bytes (the hit's flags
/// 0x40 and 0x20, else `00646e50` with the source: the first word of kind 0x28 (`00401170`), the
/// hit's +0x30, or for a hit of kind 0x2d the word at `011ca278`). With either set, the parts of
/// the body (index 0 to 14, or the asked one with the setting at `011df858`) of that actor value
/// with a limb node (process slot 0x6d0) that `00456610` does not reject and that are listed or
/// severable are marked (`00572fc0`) and made loose pieces (`008b52a0`, or through the task queue,
/// `004537b0` and `0087b440`, when the thread test `008c7aa0` says so).
#[allow(clippy::too_many_arguments)]
pub fn dismember(
    e: &mut Engine,
    this: Ptr,
    hit: u32,
    actor_value: i32,
    part_index: u32,
    first_extra: u32,
    second_extra: u32,
    chance: u32,
    limit: u32,
    rolled: u8,
) {
    let actor = this.addr();
    if blocked(e, actor) {
        return;
    }
    if !(0x19..=0x1f).contains(&actor_value) {
        let part = if hit != 0 {
            e.mem.u32(hit + 0x10)
        } else {
            part_index
        };
        e.call(
            0x0057_2fc0,
            &args![actor, u32::MAX, first_extra, second_extra, part, 0u32],
        );
        return;
    }
    if e.call(0x0057_3090, &args![actor, part_index]).bool()
        || e.call(0x0087_f3d0, &args![actor]).bool()
        || e.vcall(actor, 0x1a0, &args![0u32]).bool()
    {
        return;
    }
    let mut part_chance: u32 = 0;
    let mut part_flag = false;
    let mut part_severable = false;
    let body_parts = body_part_data(e, actor);
    if body_parts != 0 {
        let part = body_part(e, body_parts, part_index);
        if part != 0 {
            part_flag = typed_call!(FAMILY, 0x008b_4cd0, part_flag_40(e, Ptr::new(part)));
            if typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part))) {
                part_chance = u32::from(typed_call!(
                    FAMILY,
                    0x008b_4cf0,
                    part_byte_65(e, Ptr::new(part))
                ));
            }
            part_severable = part_flag && part_chance as i32 >= 100;
        }
    }
    let other_part = hit != 0 && e.mem.u32(hit + 0x10) != part_index;
    let mut outcome_20: u8 = 0;
    let mut outcome_40 = u8::from(part_severable);
    if hit != 0 {
        if hit_flag(e, hit, 0x40) {
            outcome_40 = 1;
        } else if hit_flag(e, hit, 0x20) {
            outcome_20 = 1;
        }
    }
    if outcome_20 == 0 && outcome_40 == 0 {
        let source = if other_part {
            0
        } else if first_extra != 0 && e.call(0x0040_1170, &args![first_extra]).u32() == 0x28 {
            first_extra
        } else if hit != 0 && e.mem.u32(hit + 0x30) != 0 {
            e.mem.u32(hit + 0x30)
        } else if hit != 0 && e.mem.u32(hit + 0xc) == 0x2d {
            e.mem.u32(KIND_2D_SOURCE)
        } else {
            0
        };
        let value_owner = if actor == 0 { 0 } else { actor + VALUE_OWNER };
        (outcome_20, outcome_40) = e.with_stack(8, |e, bytes| {
            let (first, second) = (bytes.addr(), bytes.addr() + 1);
            e.mem.set_u8(first, outcome_20);
            e.mem.set_u8(second, outcome_40);
            e.call(
                0x0064_6e50,
                &args![
                    value_owner,
                    source,
                    part_chance,
                    chance,
                    limit,
                    u32::from(part_flag),
                    first,
                    second
                ],
            );
            (e.mem.u8(first), e.mem.u8(second))
        });
    }
    if outcome_20 == 0 && outcome_40 == 0 {
        return;
    }
    let mut index: i32 = 0;
    while index < 0xf {
        if setting_byte(e, SINGLE_PART_SETTING) != 0 && index != -1 {
            index = part_index as i32;
        }
        let body_parts = body_part_data(e, actor);
        let part = if body_parts != 0 {
            body_part(e, body_parts, index as u32)
        } else {
            0
        };
        if part != 0 && part_value(e, part) == actor_value {
            let process = e.mem.u32(actor + PROCESS);
            let limb = e.vcall(process, 0x6d0, &args![index as u32]).u32();
            if limb != 0 && !e.call(0x0045_6610, &args![limb]).bool() {
                if outcome_40 != 0
                    && !typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part)))
                {
                    outcome_40 = 0;
                }
                if typed_call!(FAMILY, 0x008b_5190, part_flag_01(e, Ptr::new(part)))
                    || typed_call!(FAMILY, 0x008b_4360, part_flag_08(e, Ptr::new(part)))
                {
                    e.call(
                        0x0057_2fc0,
                        &args![
                            actor,
                            index as u32,
                            first_extra,
                            second_extra,
                            index as u32,
                            u32::from(outcome_40)
                        ],
                    );
                    if !typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
                        typed_call!(
                            FAMILY,
                            0x008b_52a0,
                            actor_limbs::limb_piece(
                                e,
                                Ptr::new(actor),
                                actor_value,
                                index as u32,
                                outcome_40,
                                u8::from(rolled == 0),
                                1,
                                0
                            )
                        );
                    } else {
                        let queue =
                            typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
                        e.call(
                            0x0087_b440,
                            &args![
                                queue,
                                actor,
                                actor_value,
                                index as u32,
                                u32::from(outcome_40),
                                u32::from(rolled == 0)
                            ],
                        );
                    }
                    if setting_byte(e, SINGLE_PART_SETTING) != 0 && index != -1 {
                        return;
                    }
                }
            }
        }
        index += 1;
    }
}

// Typed from 008b51b0
/// `Actor::ScriptDismember` (Xbox PDB; `thiscall(actor, second, part index, third)`, `RET 0xc`):
/// with the actor's 3D (slot 0x1d0), the part of the body part data and its actor value; with a
/// part, the actor's slot 0x3ac gets that value, twice the value owner's slot-0xc answer and
/// `third` (the slot-0xc body takes one word, so `third` pushed before it is slot 0x3ac's last).
/// Then `Actor::Dismember` without a hit, for that value (-1 without a part), `part_index`,
/// `second`, chance 0, limit 1000 and rolled when `part_index` is 0.
pub fn script_dismember(e: &mut Engine, this: Ptr, second_extra: u32, part_index: u32, third: u32) {
    let actor = this.addr();
    if e.vcall(actor, 0x1d0, &[]).u32() == 0 {
        return;
    }
    let body_parts = body_part_data(e, actor);
    let part = if body_parts != 0 {
        body_part(e, body_parts, part_index)
    } else {
        0
    };
    let mut value: i32 = -1;
    if part != 0 {
        value = part_value(e, part);
        let current = e
            .vcall(actor + VALUE_OWNER, 0xc, &args![value as u32])
            .f64();
        let doubled = x87_quiet_bits(x87_store32(x87_add(current, current)));
        e.vcall(actor, 0x3ac, &args![value as u32, doubled, third]);
    }
    typed_call!(
        FAMILY,
        0x008b_4d10,
        dismember(
            e,
            this,
            0,
            value,
            part_index,
            0,
            second_extra,
            0,
            1000,
            u8::from(part_index == 0)
        )
    );
}
