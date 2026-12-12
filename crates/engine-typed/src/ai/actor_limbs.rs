//! An actor's dismembered limbs (the `Actor` unit, `008b52a0` to `008b6ff0`): the loose piece
//! a body part becomes (`008b52a0`), the body part data's getters (`008b6200`, `008b6220`,
//! `008b6240`, `008b6260`), `Actor::HideDismemberedLimb` and `UnhideDismemberedLimb` (`008b6290`,
//! `008b64e0`), `UpdateDismemberedLimbVel` (`008b65f0`), `ClearDismemberedLimbs` and
//! `CreateDismemberedLimbs` (`008b6820`, `008b6ae0`), a limb's removal from the world
//! (`008b6df0`), `IsSkinnedToLimb` (`008b6e80`, recursive) and `FillBoneArray` (`008b6ff0`,
//! recursive, over the limb bone table at `011df270`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the scene graph's children,
//! 3D, culling, properties, walk and node constructor, the transforms' maths, the extra data's
//! dismemberment record and form, the settings, the C runtime's cast, `memset` and `atol`), and
//! so are `Actor::ReloadTargets` (`008b0b00`, [`super::actor_reactions`]) and the body part's model
//! (`008b3fe0`, [`super::actor_dismember`]). Every slot is called through the slot, and every other
//! callee by address, as the exe calls it, the sound lookup (`0058e9d0`) and the message (`005b5e40`), which an extender can override. The
//! compiler's exception frames are not modelled; the locals the callees get pointers to sit at the
//! translation's offsets in a frame of its size.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Most floats are moved: a float the exe passes with `FLD`/`FSTP` is quieted as `FLD` quiets it.
//! The computed ones are the exe's x87 steps at the running thread's precision
//! (`engine_core::x87`): a body part's angle in degrees times the double `pi / 180`, and the actor's
//! scale times the part's, each rounded as `FMUL` rounds it and stored as a float.

use super::{
    actor_dismember, actor_frame, actor_p2_items, actor_reactions, actor_steps, movement, FAMILY,
};
use crate::{
    ai_queries, animation, crt, dispatch, distant_terrain, draw, extra_data, facegen, game_update,
    multibound, pathing, scene, scripts,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The actor's process (+0x68), the word +0x10c the sounds test and the sibling +0xb0 told of the
/// new 3D.
const PROCESS: u32 = 0x68;
const SOUND_BLOCKER: u32 = 0x10c;
const SIBLING: u32 = 0xb0;
/// The setting whose byte stops humanoid creatures from being dismembered.
const DISMEMBER_BLOCK_SETTING: u32 = 0x011d_f7f8;
/// The names `"DismemberedLimb<n>_..."` of the limb nodes, a pointer per body part index.
const LIMB_NAME_TABLE: u32 = 0x0119_6d6c;
/// The double `pi / 180`.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// The limb bone table: up to [`LIMB_BONE_CAPACITY`] node pointers, counted at
/// [`LIMB_BONE_COUNT`].
const LIMB_BONES: u32 = 0x011d_f270;
const LIMB_BONE_COUNT: u32 = 0x011d_f268;
const LIMB_BONE_CAPACITY: u32 = 0x100;
/// The float setting a thrown limb's speed is.
const LIMB_VELOCITY_SETTING: u32 = 0x011c_ef14;
/// `"MODELS: Increase the MAX_LIMB_BONES ..."`, logged for a full bone table.
const LIMB_BONES_MESSAGE: u32 = 0x0108_4e78;
/// `"DismemberedLimb"`, compared against node names over its 15 bytes.
const DISMEMBERED_LIMB_PREFIX: u32 = 0x0108_4e64;
const PREFIX_LENGTH: u32 = 0xf;
/// The VATS instance, and the mode (its word +8, `0044ddc0`) in which the piece is notified.
const VATS_INSTANCE: u32 = 0x011f_2250;
const VATS_NOTIFY_MODE: u32 = 4;
/// The `ProcessLists` instance a removed limb is handed to.
const PROCESS_LISTS_INSTANCE: u32 = 0x011e_0e80;
/// A `NiNode`'s size (`00aa13e0`'s allocation, built by `00a5ecb0`).
const NODE_SIZE: u32 = 0xac;
/// The type descriptors of the dynamic cast to a humanoid creature.
const CAST_SOURCE: u32 = 0x0118_46e8;
const CAST_TARGET: u32 = 0x0118_3a00;
/// 1.0 as a float.
const ONE: u32 = 0x3f80_0000;

/// The actor's base form (`004181e0`).
fn base_form(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The reference's 3D (`0043fcd0`).
fn reference_3d(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, Ptr::new(reference))
    )
    .addr()
}

/// The reference's parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

/// The object's world node (`009611e0`).
fn world_node(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(object))
    )
}

/// A node's name (`00413f40`).
fn node_name(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, node)
    )
}

/// A node's number of children (`0043b480`).
fn child_count(e: &mut Engine, node: u32) -> u32 {
    u32::from(typed_call!(
        dispatch::FAMILY,
        0x0043_b480,
        dispatch::scene::child_count(e, Ptr::new(node))
    ))
}

/// A node's child `index` (`0043b4a0`).
fn child(e: &mut Engine, node: u32, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(node), index)
    )
    .addr()
}

/// `NiAVObject::SetAppCulled` (`00450f90`).
fn set_app_culled(e: &mut Engine, node: u32, culled: u8) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), culled)
    );
}

/// The object's collision word (`006838b0`) and its children's size (`00453470`): both non-zero
/// for a limb whose children carry collision.
fn has_child_collision(e: &mut Engine, object: u32) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, Ptr::new(object))
    ) != 0
        && typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, Ptr::new(object))
        ) != 0
}

/// The actor's body part data (its base form's slot `0x180`).
fn body_part_data(e: &mut Engine, actor: u32) -> u32 {
    let form = base_form(e, actor);
    e.vcall(form, 0x180, &args![]).u32()
}

/// The body part `part_index` of `body_parts` (`005e50f0`), or 0 without body part data.
fn body_part(e: &mut Engine, body_parts: u32, part_index: u32) -> u32 {
    if body_parts == 0 {
        return 0;
    }
    e.call(0x005e_50f0, &args![body_parts, part_index]).u32()
}

/// The limb name of the body part index into the string at `name` (`00438170`).
fn limb_name_into(e: &mut Engine, name: u32, part_index: u32) {
    let limb_name = e.mem.u32(LIMB_NAME_TABLE.wrapping_add(4 * part_index));
    e.call(0x0043_8170, &args![name, limb_name]);
}

/// A new `NiNode` (`00aa13e0` allocates [`NODE_SIZE`] bytes, `00a5ecb0` builds it), or 0 when the
/// allocation fails.
fn new_node(e: &mut Engine) -> u32 {
    let block = e.call(0x00aa_13e0, &args![NODE_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        scene::FAMILY,
        0x00a5_ecb0,
        scene::node::node_new(e, Ptr::new(block), 0)
    )
    .addr()
}

/// A new transform at `at` (`00476a80`).
fn transform_new(e: &mut Engine, at: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0047_6a80,
        dispatch::math::transform_new(e, Ptr::new(at))
    );
}

/// `this * other` into `out` (`0062c250`), copied into `into` (13 words).
fn compose_into(e: &mut Engine, this: u32, out: u32, other: u32, into: u32) {
    let composed = typed_call!(
        dispatch::FAMILY,
        0x0062_c250,
        dispatch::math::compose(e, Ptr::new(this), Ptr::new(out), Ptr::new(other))
    )
    .addr();
    copy_words(e, composed, into, 13);
}

fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

/// An `NiUpdateData` with time 0 at `at` (`0043d410`).
fn zero_update_data(e: &mut Engine, at: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, at, 0.0, 0, 0)
    );
}

/// A limb flying off: `bound_owner`'s world bound gives a centre; the direction from it to
/// `node`'s position is normalised, scaled by the limb speed setting and added as a velocity
/// (`TESHavokUtilities::AddVelocity`, `0062b8d0`). `locals` are the caller's locals for the bound
/// copy, the centre, the direction and the velocity.
fn add_limb_velocity(e: &mut Engine, bound_owner: u32, node: u32, locals: [u32; 4]) {
    let [bound_copy, centre, direction, velocity] = locals;
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, bound_owner));
    copy_words(e, bound, bound_copy, 4);
    let centre_source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound_copy));
    copy_words(e, centre_source, centre, 3);
    let position = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, node)
    );
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(position), Ptr::new(direction), Ptr::new(centre))
    );
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(direction))
    );
    let factor_at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, LIMB_VELOCITY_SETTING)
    );
    let factor = f32::from_bits(x87_quiet_bits(e.mem.u32(factor_at)));
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, Ptr::new(direction), Ptr::new(velocity), factor)
    );
    e.call(0x0062_b8d0, &args![node, velocity, 0u32]);
}

/// The flags of [`limb_piece`]: hide only (the model of the body part instead of a clone), the
/// effect objects at the parent, the explosion and debris, and the hide through the process
/// skipped.
#[derive(Clone, Copy)]
struct PieceFlags {
    hide_only: u8,
    effects_at_parent: u8,
    explosion: u8,
    no_queue: u8,
}

// Typed from 008b52a0
/// Turns the body part `part_index` of a dismembered actor into a loose piece (`thiscall`, `RET
/// 0x18`). Nothing for a humanoid creature (or an actor whose slot `0x218` answers true) while the
/// block setting's byte is set. With `hide_only` the part's limb (process slot `0x6d0`) is first
/// looked for among the root's children by its limb name and, when found, only hidden
/// ([`hide_dismembered_limb`]). Otherwise a node is added under the root, the part's transform is
/// built from the body part data (offset, angles in degrees as a rotation) and composed with its
/// parent's, and the piece is a clone of the limb placed at the limb's transform relative to the
/// root (with `hide_only`: the body part's model, `008b3fe0`); without either, a plain node. The
/// limb's children lose their collision, the piece gets collision, motion and a velocity, then the
/// explosion, debris and sound effect objects, the hide (process slot `0x73c` or
/// [`hide_dismembered_limb`]), the VATS notifications and the properties' update follow.
#[allow(clippy::too_many_arguments)]
pub fn limb_piece(
    e: &mut Engine,
    this: Ptr,
    actor_value: i32,
    part_index: u32,
    hide_only: u8,
    effects_at_parent: u8,
    explosion: u8,
    no_queue: u8,
) {
    let flags = PieceFlags {
        hide_only,
        effects_at_parent,
        explosion,
        no_queue,
    };
    e.with_stack(0x324, |e, frame| {
        piece_in_frame(e, this.addr(), actor_value, part_index, flags, frame.addr());
    });
}

/// [`limb_piece`]'s body over its 0x324-byte frame.
fn piece_in_frame(
    e: &mut Engine,
    this: u32,
    actor_value: i32,
    part_index: u32,
    flags: PieceFlags,
    frame: u32,
) {
    let name = frame + 0x314;
    let second_name = frame + 0x144;
    let cloning = frame + 0x248;
    let transform_a = frame + 0x264;
    let transform_b = frame + 0x2c4;
    let transform_c = frame + 0x1dc;
    let transform_d = frame + 0x210;
    let composed_part = frame + 0xe0;
    let composed_limb = frame + 0xac;
    let euler = frame + 0x298;
    let angle_out = frame + 0x114;
    let zero_vector = frame + 0x2ac;
    let part_offset_at = frame + 0x138;
    let inverse_scratch = frame + 0x78;
    let burst = [0x1a0, 0x1b0, 0x178, 0x184].map(|offset| frame + offset);
    let out_word = frame + 0x190;
    let handle_out = frame + 0x6c;
    let hide_only = flags.hide_only;

    let form = base_form(e, this);
    let cast = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0, CAST_SOURCE, CAST_TARGET, 0)
    );
    let humanoid = cast != 0 && e.call(0x005f_bf20, &args![cast]).bool();
    if humanoid || e.vcall(this, 0x218, &args![]).bool() {
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, DISMEMBER_BLOCK_SETTING)
        );
        if e.mem.u8(setting) != 0 {
            return;
        }
    }
    let root = reference_3d(e, this);
    let cell = parent_cell(e, this);
    let havok = typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    );
    let process = e.mem.u32(this + PROCESS);
    let limb = e.vcall(process, 0x6d0, &args![part_index]).u32();
    limb_name_into(e, name, part_index);
    if hide_only != 0 {
        let count = child_count(e, root);
        for child_index in 0..count {
            let node = child(e, root, child_index);
            if node == 0 {
                continue;
            }
            let node_name = node_name(e, node);
            if e.call(0x009a_3830, &args![node_name, name]).bool() {
                typed_call!(
                    FAMILY,
                    0x008b_6290,
                    hide_dismembered_limb(e, Ptr::new(this), part_index, limb, node, hide_only)
                );
                e.call(0x0043_81b0, &args![name]);
                return;
            }
        }
    }
    let body_parts = body_part_data(e, this);
    let part_data = body_part(e, body_parts, part_index);
    typed_call!(
        FAMILY,
        0x008b_6ff0,
        fill_bone_array(e, Ptr::new(this), limb, 0)
    );
    let group = new_node(e);
    e.call(0x00a5_b950, &args![group, name]);
    e.vcall(root, 0xdc, &args![group, 1u32]);
    zero_update_data(e, zero_vector);
    e.vcall(group, 0xb8, &args![zero_vector]);
    let path = typed_call!(FAMILY, 0x008b_6200, part_path(e, Ptr::new(part_data)));
    e.call(0x0043_8170, &args![second_name, path]);
    let mut parent = e.vcall(root, 0x9c, &args![second_name]).u32();
    e.call(0x0043_81b0, &args![second_name]);
    if parent == 0 {
        parent = limb;
    }
    transform_new(e, transform_b);
    transform_new(e, transform_a);
    let offset = typed_call!(
        FAMILY,
        0x008b_6260,
        part_offset(e, Ptr::new(part_data), Ptr::new(part_offset_at))
    )
    .addr();
    copy_words(e, offset, transform_a + 0x24, 3);
    let factor = f64::from_bits(e.mem.u64(DEGREES_TO_RADIANS));
    let mut angles = [0u32; 3];
    for slot in [2u32, 1, 0] {
        let at = e
            .call(0x009f_8300, &args![part_data, angle_out + 12 * slot])
            .u32();
        let degrees = x87_load32(e.mem.u32(at + 4 * slot));
        angles[slot as usize] = x87_quiet_bits(x87_store32(x87_mul(degrees, factor)));
    }
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, euler, angles[0], angles[1], angles[2])
    );
    let (x, y, z) = (e.mem.u32(euler), e.mem.u32(euler + 4), e.mem.u32(euler + 8));
    e.call(0x00a5_9540, &args![transform_a, x, y, z]);
    e.mem.set_u32(transform_a + 0x30, ONE);
    let parent_transform = e.call(0x0046_1130, &args![parent]).u32();
    compose_into(e, parent_transform, composed_part, transform_a, transform_b);
    let mut clone = if hide_only == 0 {
        let clone = clone_limb(e, this, limb, cloning);
        place_clone(
            e,
            root,
            limb,
            clone,
            [transform_c, transform_d, composed_limb],
        );
        if flags.explosion != 0 {
            explosion_and_debris(e, this, part_data, transform_b);
        }
        e.call(0x004a_d270, &args![cloning]);
        clone
    } else {
        typed_call!(
            FAMILY,
            0x008b_3fe0,
            actor_dismember::spawn_part_model(
                e,
                Ptr::new(this),
                part_index,
                parent,
                transform_b,
                flags.explosion != 0
            )
        )
    };
    if clone == 0 {
        clone = new_node(e);
    }
    if hide_only == 0 {
        let handle = e.vcall(clone, 0xc, &args![]).u32();
        let process = e.mem.u32(this + PROCESS);
        e.vcall(process, 0x6cc, &args![part_index, handle]);
    }
    if has_child_collision(e, limb) {
        let mut child_index = 0;
        while child_index < child_count(e, limb) {
            let node = child(e, limb, child_index);
            if node != 0 {
                e.call(0x00c6_9ee0, &args![node, 1u32, 1u32]);
                e.call(0x00c6_a200, &args![node, 1u32, 1u32, 1u32]);
            }
            child_index += 1;
        }
    }
    if clone != 0 {
        let collision = e.call(0x004b_5260, &args![clone]).u32();
        if collision != 0 {
            let body = typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, Ptr::new(collision))
            );
            if body != 0 {
                e.call(0x00c8_ec60, &args![body]);
            }
        }
        e.vcall(group, 0xdc, &args![clone, 1u32]);
        e.call(0x00c6_bd00, &args![clone, 1u32]);
        zero_update_data(e, out_word);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(clone), out_word)
        );
        e.call(0x00c6_a350, &args![clone, 1u32, 1u32, 1u32, 1u32]);
        e.vcall(havok, 0xd0, &args![clone, 1u32, 0u32, 0u32, 1u32]);
        let actor_root = e.vcall(this, 0x1d0, &args![]).u32();
        add_limb_velocity(e, actor_root, clone, burst);
    }
    if flags.explosion != 0 {
        let targets = [
            (flags.effects_at_parent != 0, parent),
            (hide_only == 0, clone),
        ];
        sound_effects(
            e,
            this,
            part_data,
            hide_only,
            transform_b,
            inverse_scratch,
            targets,
        );
    }
    set_app_culled(e, limb, 1);
    let process = e.mem.u32(this + PROCESS);
    if hide_only != 0 && process != 0 && flags.no_queue == 0 {
        e.vcall(
            process,
            0x73c,
            &args![part_index, limb, clone, u32::from(hide_only)],
        );
    } else {
        typed_call!(
            FAMILY,
            0x008b_6290,
            hide_dismembered_limb(e, Ptr::new(this), part_index, limb, clone, hide_only)
        );
    }
    if hide_only == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_INSTANCE))
            == VATS_NOTIFY_MODE
        && clone != 0
    {
        vats_notifications(e, actor_value, clone);
    }
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(root))
    );
    let sibling = e.mem.u32(this + SIBLING);
    if sibling != 0 {
        let handle = typed_call!(
            FAMILY,
            0x0093_1ed0,
            movement::controller_word(e, Ptr::new(this), handle_out)
        );
        let value = e.call(0x004a_3a20, &args![handle]).u32();
        let actor_root = e.vcall(this, 0x1d0, &args![]).u32();
        e.call(0x00ca_2ad0, &args![sibling, actor_root, value]);
    }
    e.call(0x0043_81b0, &args![name]);
}

/// [`limb_piece`]'s clone of the limb (`NiObject::Clone` with the cloning process at `cloning`);
/// when the clone's reference object (`004ade00`) has a world node and is not worn by the actor
/// (its inventory changes' items, slot `0x1e8`, `004aaf30`'s byte +0xc), that node drops it (slot
/// `0xe8`).
fn clone_limb(e: &mut Engine, this: u32, limb: u32, cloning: u32) -> u32 {
    e.call(0x004a_d050, &args![cloning, 1.0f32]);
    e.call(0x004a_d240, &args![cloning, 1.0f32]);
    let clone = e.call(0x00a5_d2c0, &args![limb, cloning]).u32();
    let reference = typed_call!(FAMILY, 0x0089_1350, actor_p2_items::node_key(e));
    let other = e.call(0x004a_de00, &args![clone, reference]).u32();
    if other == 0 || other == clone || world_node(e, other) == 0 {
        return clone;
    }
    let owner = if e.vcall(this, 0x1e8, &args![]).u32() != 0 {
        let list = e.vcall(this, 0x1e8, &args![]).u32();
        e.call(0x0040_7840, &args![list]).u32()
    } else {
        0
    };
    let head = if owner != 0 {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, owner + 0xe0))
    } else {
        0
    };
    let mut node = if head != 0 {
        typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, Ptr::new(head))
        )
    } else {
        0
    };
    let mut matched: u8 = 0;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 || matched != 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        let table = e.vcall(this, 0x1e8, &args![]).u32();
        let found = e.call(0x004a_af30, &args![table, item]).u32();
        matched = if found != 0 { e.mem.u8(found + 0xc) } else { 0 };
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if matched == 0 {
        let world = world_node(e, other);
        e.vcall(world, 0xe8, &args![other]);
    }
    clone
}

/// [`limb_piece`]'s placing of the clone at the limb's transform relative to the root's (the
/// root's inverse, scene `008b42e0`, times the limb's), through `transforms` (the two transforms
/// and the composition's output).
fn place_clone(e: &mut Engine, root: u32, limb: u32, clone: u32, transforms: [u32; 3]) {
    let [transform_c, transform_d, composed_limb] = transforms;
    transform_new(e, transform_c);
    transform_new(e, transform_d);
    let root_transform = e.call(0x0046_1130, &args![root]).u32();
    typed_call!(
        scene::FAMILY,
        0x008b_42e0,
        scene::skin::transform_inverse(e, Ptr::new(root_transform), Ptr::new(transform_c))
    );
    let limb_transform = e.call(0x0046_1130, &args![limb]).u32();
    compose_into(e, transform_c, composed_limb, limb_transform, transform_d);
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, Ptr::new(clone), Ptr::new(transform_d + 0x24))
    );
    e.call(0x0043_fa80, &args![clone, transform_d]);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(transform_d + 0x30)));
    typed_call!(
        animation::FAMILY,
        0x0044_0490,
        animation::bone::set_scale(e, Ptr::new(clone), scale)
    );
}

/// [`limb_piece`]'s explosion of the body part (`004fb070`, made by `009ac9c0` at the part's
/// transform) and its debris (`00407840` with the count `008b6220`, scaled by the actor's scale
/// times the part's, `004fa6f0`).
fn explosion_and_debris(e: &mut Engine, this: u32, part_data: u32, transform: u32) {
    if e.call(0x004f_b070, &args![part_data]).u32() != 0 {
        let place = parent_cell(e, this);
        let effect = e.call(0x004f_b070, &args![part_data]).u32();
        let mut words = vec![effect, 0, 0, place];
        for word in 0..3 {
            words.push(e.mem.u32(transform + 0x24 + 4 * word));
        }
        for word in 0..9 {
            words.push(e.mem.u32(transform + 4 * word));
        }
        e.call(0x009a_c9c0, &words);
    }
    if e.call(0x0040_7840, &args![part_data]).u32() != 0
        && typed_call!(FAMILY, 0x008b_6220, part_byte_78(e, Ptr::new(part_data))) > 0
    {
        let actor_scale = e.call(0x0056_7400, &args![this]).f64();
        let part_scale = e.call(0x0064_47b0, &args![part_data]).f64();
        let scale = x87_quiet_bits(x87_store32(x87_mul(part_scale, actor_scale)));
        let count = typed_call!(FAMILY, 0x008b_6220, part_byte_78(e, Ptr::new(part_data)));
        let place = parent_cell(e, this);
        let object = e.call(0x0040_7840, &args![part_data]).u32();
        e.call(
            0x004f_a6f0,
            &args![object, place, transform + 0x24, u32::from(count), scale],
        );
    }
}

/// [`limb_piece`]'s sound effect objects: the body part's sound kind (`005e3fc0` with `hide_only`,
/// `004fd400` otherwise) looked up for the base form (`0058e9d0`, by address: an extender can
/// override it); with a model there and the actor's word +0x10c clear, an effect object
/// (`00689210`) per enabled target (the parent, then the clone with the inverse rotation), each
/// with its sound attached when the sound asks for it.
fn sound_effects(
    e: &mut Engine,
    this: u32,
    part_data: u32,
    hide_only: u8,
    transform: u32,
    inverse_scratch: u32,
    targets: [(bool, u32); 2],
) {
    let kind = if hide_only != 0 {
        e.call(0x005e_3fc0, &args![part_data]).u32()
    } else {
        e.call(0x004f_d400, &args![part_data]).u32()
    };
    let sound = if kind != 0 {
        let form = base_form(e, this);
        let selector = e.vcall(form + 0x30, 0x58, &args![]).u32();
        e.call(0x0058_e9d0, &args![kind, selector]).u32()
    } else {
        0
    };
    let list = if sound != 0 { sound + 0x18 } else { 0 };
    if list == 0
        || e.call(0x0048_cee0, &args![list]).u32() == 0
        || e.mem.u32(this + SOUND_BLOCKER) != 0
    {
        return;
    }
    for (round, (enabled, target)) in targets.into_iter().enumerate() {
        if !enabled {
            continue;
        }
        let actor_scale = x87_store32(e.call(0x0056_7400, &args![this]).f64());
        let position: Vec<u32> = (0..3)
            .map(|word| e.mem.u32(transform + 0x24 + 4 * word))
            .collect();
        let matrix_at = if round == 0 {
            transform
        } else {
            e.call(0x004b_45b0, &args![transform, inverse_scratch])
                .u32()
        };
        let matrix: Vec<u32> = (0..9).map(|word| e.mem.u32(matrix_at + 4 * word)).collect();
        let handle = e.vcall(list, 0x14, &args![]).u32();
        let place = parent_cell(e, this);
        let mut words = vec![place, ONE, handle];
        words.extend(matrix);
        words.extend(position);
        words.extend_from_slice(&[actor_scale, 7, target]);
        let created = e.call(0x0068_9210, &words).u32();
        if typed_call!(
            multibound::FAMILY,
            0x0067_33e0,
            multibound::getters::word_at_48(e, Ptr::new(sound))
        ) != 0
        {
            e.call(0x0068_a8d0, &args![created, sound]);
            let block =
                typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x10)).addr();
            let object = if block != 0 {
                let extra = typed_call!(FAMILY, 0x008b_6240, part_byte_a8(e, Ptr::new(part_data)));
                e.call(0x004a_2c70, &args![block, created, sound, u32::from(extra)])
                    .u32()
            } else {
                0
            };
            e.call(0x004a_1a50, &args![object]);
        }
    }
}

/// [`limb_piece`]'s VATS notifications: when the current action's actor value
/// (+0x10) is `actor_value`, its target is told of the clone (`0058cbc0` when `00639b40`
/// answers 2, `0058ccf0` when its parent cell word is 2).
fn vats_notifications(e: &mut Engine, actor_value: i32, clone: u32) {
    let action = e.call(0x009c_71c0, &args![VATS_INSTANCE]).u32();
    if action == 0 || e.mem.u32(action + 0x10) != actor_value as u32 {
        return;
    }
    let target = typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, Ptr::new(VATS_INSTANCE))
    );
    if target == 0 {
        return;
    }
    if e.call(0x0063_9b40, &args![target]).u32() == 2 {
        e.call(0x0058_cbc0, &args![target, clone]);
    }
    if parent_cell(e, target) == 2 {
        e.call(0x0058_ccf0, &args![target, clone]);
    }
}

// Typed from 008b6200
/// Body part data entry: `00559450` of its member +0x24 (the path).
pub fn part_path(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x24))
    )
}

// Typed from 008b6220
/// Body part data entry: its byte +0x78 (the debris count).
pub fn part_byte_78(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x78))
}

// Typed from 008b6240
/// Body part data entry: its byte +0xa8.
pub fn part_byte_a8(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0xa8))
}

// Typed from 008b6260
/// Body part data entry: its three words +0x88 (the offset) copied to `out`; answers `out`.
pub fn part_offset(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_words(e, this.addr().wrapping_add(0x88), out.addr(), 3);
    out
}

// Typed from 008b6290
/// `Actor::HideDismemberedLimb` (Xbox PDB, `thiscall`, `RET 0x10`): each child of the actor's 3D
/// that `004910d0` accepts, is not `owner`'s world node and is skinned to `limb`
/// ([`is_skinned_to_limb`]) is hidden for the body part `part_index` (`005e4730`; culled for part
/// 0, else `005e55e0`). Without `hide_only` a clone of it (cloning process in a 0x40-byte local)
/// is shown instead (`005e4970`, `005e5750`), attached to the owner's world node (slot `0xdc`) and
/// to the owner's skeleton (`004ade40`). Nothing without the body part or the limb.
pub fn hide_dismembered_limb(
    e: &mut Engine,
    this: Ptr,
    part_index: u32,
    limb: u32,
    owner: u32,
    hide_only: u8,
) {
    let this = this.addr();
    let root = reference_3d(e, this);
    let world = if owner != 0 { world_node(e, owner) } else { 0 };
    let body_parts = body_part_data(e, this);
    let part = body_part(e, body_parts, part_index);
    if part == 0 || limb == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, root) {
        let node = child(e, root, index);
        if node != 0
            && e.call(0x0049_10d0, &args![node]).bool()
            && node != world
            && typed_call!(
                FAMILY,
                0x008b_6e80,
                is_skinned_to_limb(e, Ptr::new(this), node, limb)
            )
        {
            if hide_only != 0 {
                e.call(0x005e_4730, &args![part_index, node]);
                if part_index == 0 {
                    set_app_culled(e, node, 1);
                } else {
                    e.call(
                        0x005e_55e0,
                        &args![body_parts, limb, root, part_index, node],
                    );
                }
            } else {
                e.with_stack(0x40, |e, cloning| {
                    let cloning = cloning.addr();
                    e.call(0x004a_d050, &args![cloning, 1.0f32]);
                    let clone = e.call(0x00a5_d2c0, &args![node, cloning]).u32();
                    e.call(0x005e_4730, &args![part_index, node]);
                    e.call(
                        0x005e_55e0,
                        &args![body_parts, limb, root, part_index, node],
                    );
                    e.call(0x005e_4970, &args![part_index, clone]);
                    e.call(
                        0x005e_5750,
                        &args![body_parts, limb, root, part_index, clone],
                    );
                    e.vcall(world, 0xdc, &args![clone, 1u32]);
                    let skeleton = e.vcall(owner, 0xc, &args![]).u32();
                    e.call(0x004a_de40, &args![skeleton, clone, 0u32, 0u32]);
                    e.call(0x004a_d270, &args![cloning]);
                });
            }
        }
        index += 1;
    }
}

// Typed from 008b64e0
/// `Actor::UnhideDismemberedLimb` (Xbox PDB, `thiscall`, `RET 8`): each child of the actor's 3D
/// that `004910d0` accepts and that is skinned to `limb` is shown again for the body part
/// `part_index` (unculled first for part 0, `005e4890`, `005e5750`). Nothing without the body part
/// or the limb.
pub fn unhide_dismembered_limb(e: &mut Engine, this: Ptr, part_index: u32, limb: u32) {
    let this = this.addr();
    let root = reference_3d(e, this);
    let body_parts = body_part_data(e, this);
    let part = body_part(e, body_parts, part_index);
    if part == 0 || limb == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, root) {
        let node = child(e, root, index);
        if node != 0
            && e.call(0x0049_10d0, &args![node]).bool()
            && typed_call!(
                FAMILY,
                0x008b_6e80,
                is_skinned_to_limb(e, Ptr::new(this), node, limb)
            )
        {
            if part_index == 0 {
                set_app_culled(e, node, 0);
            }
            e.call(0x005e_4890, &args![part_index, node]);
            e.call(
                0x005e_5750,
                &args![body_parts, limb, root, part_index, node],
            );
        }
        index += 1;
    }
}

// Typed from 008b65f0
/// `Actor::UpdateDismemberedLimbVel` (Xbox PDB, `thiscall`): with the dismemberment record
/// (`0042e8c0` of the extra data list `005d43c0`) and the actor's 3D's node list (slot `0x1d0`,
/// then slot `0xc`), the list is activated (`00c6a270`) when the record has entries, and for each
/// entry the first node named after its body part's limb (`009a3830`) is thrown
/// ([`add_limb_velocity`]). The frame is the exe's 0x70 bytes.
pub fn update_dismembered_limb_vel(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let list = e.call(0x005d_43c0, &args![this]).u32();
    let record = typed_call!(
        extra_data::FAMILY,
        0x0042_e8c0,
        extra_data::more_setters::dismemberment(e, list)
    );
    if record == 0 || e.vcall(this, 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let root = e.vcall(this, 0x1d0, &args![]).u32();
    let nodes = e.vcall(root, 0xc, &args![]).u32();
    let count = typed_call!(
        FAMILY,
        0x008b_6800,
        actor_steps::count_at_20(e, Ptr::new(record))
    );
    if nodes == 0 {
        return;
    }
    if count != 0 {
        e.call(0x00c6_a270, &args![nodes, 1u32, 1u32, 0u32]);
    }
    e.with_stack(0x70, |e, frame| {
        let frame = frame.addr();
        let name = frame + 0x4c;
        let burst = [0x24, 0x34, 0xc, 0x18].map(|offset| frame + offset);
        for entry_index in 0..count {
            let entry = e.call(0x0044_1420, &args![record, entry_index]).u32();
            let part_index = u32::from(e.mem.u8(entry));
            limb_name_into(e, name, part_index);
            let mut found = 0;
            let mut node_index = 0;
            while node_index < child_count(e, nodes) && found == 0 {
                let node = child(e, nodes, node_index);
                if node != 0 {
                    let node_name = node_name(e, node);
                    if e.call(0x009a_3830, &args![node_name, name]).bool() {
                        found = node;
                    }
                }
                node_index += 1;
            }
            if found != 0 {
                add_limb_velocity(e, nodes, found, burst);
            }
            e.call(0x0043_81b0, &args![name]);
        }
    });
}

// Typed from 008b6820
/// `Actor::ClearDismemberedLimbs` (Xbox PDB, `thiscall`): the dismemberment record is removed
/// (`0042e8e0`); with 3D, a process and body part data, every node of the 3D's list whose name
/// starts with `"DismemberedLimb"` loses its objects (`00c69ee0`), leaves the list (slot `0xf0`)
/// and sets the bit of its number (`atol` after the prefix) in a 16-bit mask. With bits set the
/// targets are reloaded (`008b0b00`), process slot `0x6c8` is called, and each flagged part's limb
/// gets its bones ([`fill_bone_array`]), is unculled, shown ([`unhide_dismembered_limb`]) and its
/// children's collision is enabled again (`00c6a200`, and the cell's havok world's slot `0xd0`).
pub fn clear_dismembered_limbs(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let list = e.call(0x005d_43c0, &args![this]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0042_e8e0,
        extra_data::more_setters::remove_dismemberment(e, list)
    );
    let root = reference_3d(e, this);
    let body_parts = body_part_data(e, this);
    if root == 0 || process(e, this) == 0 || body_parts == 0 {
        return;
    }
    let nodes = e.vcall(root, 0xc, &args![]).u32();
    if nodes == 0 {
        return;
    }
    let mut mask: u32 = 0;
    let count = child_count(e, nodes);
    for index in 0..count {
        let node = child(e, nodes, index);
        if node == 0 {
            continue;
        }
        let node_name = node_name(e, node);
        let name = e.call(0x0043_b1b0, &args![node_name]).u32();
        if name == 0
            || e.call(
                0x0045_64f0,
                &args![name, DISMEMBERED_LIMB_PREFIX, PREFIX_LENGTH],
            )
            .u32()
                != 0
        {
            continue;
        }
        let number = typed_call!(
            crt::FAMILY,
            0x00ec_a6d3,
            crt::str2::atol(e, Ptr::new(name + PREFIX_LENGTH))
        ) as u32;
        e.call(0x00c6_9ee0, &args![node, 1u32, 1u32]);
        e.vcall(nodes, 0xf0, &args![index]);
        mask = (mask | 1u32.wrapping_shl(number)) & 0xffff;
    }
    if mask == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x008b_0b00,
        actor_reactions::reload_targets(e, Ptr::new(this), 0)
    );
    let form = base_form(e, this);
    let process_now = process(e, this);
    let body_parts = e.vcall(form, 0x180, &args![]).u32();
    e.vcall(process_now, 0x6c8, &args![root, body_parts]);
    let cell = parent_cell(e, this);
    let havok = typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    );
    for part_index in 0..0xfu32 {
        if mask & (1 << part_index) == 0 {
            continue;
        }
        let process_now = process(e, this);
        let limb = e.vcall(process_now, 0x6d0, &args![part_index]).u32();
        if limb == 0 {
            continue;
        }
        typed_call!(
            FAMILY,
            0x008b_6ff0,
            fill_bone_array(e, Ptr::new(this), limb, 0)
        );
        set_app_culled(e, limb, 0);
        typed_call!(
            FAMILY,
            0x008b_64e0,
            unhide_dismembered_limb(e, Ptr::new(this), part_index, limb)
        );
        if has_child_collision(e, limb) {
            let mut child_index = 0;
            while child_index < child_count(e, limb) {
                let node = child(e, limb, child_index);
                if node != 0 {
                    e.call(0x00c6_a200, &args![node, 0u32, 1u32, 1u32]);
                    if havok != 0 {
                        e.vcall(havok, 0xd0, &args![node, 1u32, 0u32, 0u32, 1u32]);
                    }
                }
                child_index += 1;
            }
        }
    }
}

// Typed from 008b6ae0
/// `Actor::CreateDismemberedLimbs` (Xbox PDB, `thiscall`): with the dismemberment record, 3D, a
/// process, body part data and entries (the record's word +0xc), each entry (`00441420`: the part
/// index, the hide-only byte, a byte that skips the equipment, a byte that asks for the limb's
/// removal) whose body part exists and whose limb's world node is not already named after the limb
/// is rebuilt. For a creature (slot `0x218`) without the skip byte the entry's equipment (+4) is
/// compared once with the worn one (`00605fc0` into a local array, `004387b0`) and applied
/// (`00605e70`) unless the first comparison found it the same; then the bones are filled, the limb
/// shown and the piece made ([`limb_piece`]), and the limb removed ([`remove_limb`]) when asked.
/// Applied equipment reloads the targets (`008b0b00`) and calls process slot `0x468` with 1. The
/// locals sit in a 0x78-byte frame.
pub fn create_dismembered_limbs(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let list = e.call(0x005d_43c0, &args![this]).u32();
    let record = typed_call!(
        extra_data::FAMILY,
        0x0042_e8c0,
        extra_data::more_setters::dismemberment(e, list)
    );
    if record == 0 {
        return;
    }
    let root = e.vcall(this, 0x1d0, &args![]).u32();
    let body_parts = body_part_data(e, this);
    if root == 0 || process(e, this) == 0 || body_parts == 0 {
        return;
    }
    let mut applied = false;
    if e.mem.u16(record + 0xc) != 0 {
        let (creature_form, creature) = if e.vcall(this, 0x218, &args![]).bool() {
            (base_form(e, this), this)
        } else {
            (0, 0)
        };
        let count = typed_call!(
            FAMILY,
            0x008b_6800,
            actor_steps::count_at_20(e, Ptr::new(record))
        );
        e.with_stack(0x78, |e, frame| {
            let name = frame.addr() + 0x1c;
            let equipment = frame.addr() + 0x24;
            let mut compared = false;
            for index in 0..count {
                let entry = e.call(0x0044_1420, &args![record, index]).u32();
                let part_index = u32::from(e.mem.u8(entry));
                let part = e.call(0x005e_50f0, &args![body_parts, part_index]).u32();
                if part == 0 {
                    continue;
                }
                let process_now = process(e, this);
                let limb = e.vcall(process_now, 0x6d0, &args![part_index]).u32();
                if limb != 0 {
                    let world = world_node(e, limb);
                    limb_name_into(e, name, part_index);
                    let node_name = node_name(e, world);
                    let present = e.call(0x009a_3830, &args![node_name, name]).bool();
                    e.call(0x0043_81b0, &args![name]);
                    if present {
                        continue;
                    }
                }
                if creature_form != 0 && e.mem.u8(entry + 2) == 0 {
                    let mut same = false;
                    if !compared {
                        typed_call!(
                            extra_data::FAMILY,
                            0x0042_f570,
                            extra_data::arrays::bound_object_array_new(e, equipment)
                        );
                        let worn = e.vcall(creature, 0x1e8, &args![]).u32();
                        e.call(0x0060_5fc0, &args![creature_form, this, worn, equipment]);
                        same = e.call(0x0043_87b0, &args![equipment, entry + 4]).bool();
                        compared = true;
                        typed_call!(
                            extra_data::FAMILY,
                            0x0042_ff80,
                            extra_data::arrays::bound_object_array_drop(e, equipment)
                        );
                    }
                    if !same {
                        let worn = e.vcall(creature, 0x1e8, &args![]).u32();
                        e.call(0x0060_5e70, &args![creature_form, this, worn, entry + 4]);
                        applied = true;
                    }
                }
                typed_call!(
                    FAMILY,
                    0x008b_6ff0,
                    fill_bone_array(e, Ptr::new(this), limb, 0)
                );
                typed_call!(
                    FAMILY,
                    0x008b_64e0,
                    unhide_dismembered_limb(e, Ptr::new(this), part_index, limb)
                );
                let value = i32::from(e.call(0x005e_5190, &args![part]).u8() as i8);
                let hide_only = e.mem.u8(entry + 1);
                typed_call!(
                    FAMILY,
                    0x008b_52a0,
                    limb_piece(e, Ptr::new(this), value, part_index, hide_only, 0, 0, 1)
                );
                if e.mem.u8(entry + 3) != 0 {
                    typed_call!(
                        FAMILY,
                        0x008b_6df0,
                        remove_limb(e, Ptr::new(this), part_index)
                    );
                }
            }
        });
    }
    if applied {
        typed_call!(
            FAMILY,
            0x008b_0b00,
            actor_reactions::reload_targets(e, Ptr::new(this), 0)
        );
        let process_now = process(e, this);
        e.vcall(process_now, 0x468, &args![1u32]);
    }
}

// Typed from 008b6df0
/// Removes the limb of the body part `part_index` from the world (`thiscall`, `RET 4`):
/// `00573050(this, part_index, 1)`; a limb (process slot `0x6d0`) with a world node has that node
/// culled and its objects removed (`00c69ee0`), and is handed to the process lists (`00974290`).
/// Answers whether it was.
pub fn remove_limb(e: &mut Engine, this: Ptr, part_index: u32) -> bool {
    let this = this.addr();
    e.call(0x0057_3050, &args![this, part_index, 1u32]);
    let process_now = process(e, this);
    let limb = e.vcall(process_now, 0x6d0, &args![part_index]).u32();
    if limb == 0 {
        return false;
    }
    let world = world_node(e, limb);
    if world == 0 {
        return false;
    }
    set_app_culled(e, world, 1);
    e.call(0x00c6_9ee0, &args![world, 1u32, 1u32]);
    e.call(0x0097_4290, &args![PROCESS_LISTS_INSTANCE, limb]);
    true
}

// Typed from 008b6e80
/// `Actor::IsSkinnedToLimb` (Xbox PDB, `thiscall`, `RET 8`): whether `node` (slot `0x18` non-zero:
/// skinned) or one of its children (slot `0xc` with slot `0x10` clear: a node; recursive) has a
/// skin bone (`0043fad0`'s skin data `005585e0`, its count `008041a0`, its bones `00825c00`) in the
/// limb bone table. `limb` is only passed on.
pub fn is_skinned_to_limb(e: &mut Engine, this: Ptr, node: u32, limb: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut skinned = 0;
    if e.vcall(node, 0x18, &args![]).u32() != 0 {
        skinned = node;
    } else if e.vcall(node, 0xc, &args![]).u32() != 0 && e.vcall(node, 0x10, &args![]).u32() == 0 {
        let children = e.vcall(node, 0xc, &args![]).u32();
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child(e, children, index);
            if typed_call!(
                FAMILY,
                0x008b_6e80,
                is_skinned_to_limb(e, this, child, limb)
            ) {
                return true;
            }
            index += 1;
        }
    }
    if skinned == 0 || e.vcall(skinned, 0x18, &args![]).u32() == 0 {
        return false;
    }
    let skin = e.call(0x0043_fad0, &args![skinned]).u32();
    if skin == 0 {
        return false;
    }
    let bones = typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(skin))
    );
    let count = typed_call!(
        FAMILY,
        0x0080_41a0,
        actor_frame::generic_location(e, Ptr::new(bones))
    );
    let list = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(skin))
    );
    for index in 0..count {
        let bone = e.mem.u32(list + 4 * index);
        let mut slot = 0;
        while slot < e.mem.u32(LIMB_BONE_COUNT) {
            if e.mem.u32(LIMB_BONES + 4 * slot) == bone {
                return true;
            }
            slot += 1;
        }
    }
    false
}

// Typed from 008b6ff0
/// `Actor::FillBoneArray` (Xbox PDB, `thiscall`, `RET 8`): `node` (when its slot `0xc` answers
/// non-zero) and, recursively, its children are added to the limb bone table; without `keep` the
/// table is cleared first (`memset`). A full table logs its message (`005b5e40` with the actor's
/// name, `0055d520`; by address: an extender can override it) instead of adding.
pub fn fill_bone_array(e: &mut Engine, this: Ptr, node: u32, keep: u8) {
    if keep == 0 {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, Ptr::new(LIMB_BONES), 0, 4 * LIMB_BONE_CAPACITY)
        );
        e.mem.set_u32(LIMB_BONE_COUNT, 0);
    }
    if node == 0 || e.vcall(node, 0xc, &args![]).u32() == 0 {
        return;
    }
    let count = e.mem.u32(LIMB_BONE_COUNT);
    if count >= LIMB_BONE_CAPACITY {
        let name = e.call(0x0055_d520, &args![this]).u32();
        e.call(
            0x005b_5e40,
            &args![LIMB_BONES_MESSAGE, name, count, LIMB_BONE_CAPACITY],
        );
    } else {
        e.mem.set_u32(LIMB_BONES + 4 * count, node);
        e.mem.set_u32(LIMB_BONE_COUNT, count + 1);
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child(e, node, index);
        typed_call!(FAMILY, 0x008b_6ff0, fill_bone_array(e, this, child, 1));
        index += 1;
    }
}
