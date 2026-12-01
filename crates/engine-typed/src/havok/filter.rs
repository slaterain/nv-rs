//! `bhkCollisionFilter` (the Xbox PDB's `bhkCollisionFilter` source unit): whether two collision
//! filter infos may collide, and the filter's pair tests that ask it, which the collision agents and
//! the ray casts run for every pair they meet. A filter info is one word: the layer (low 7 bits),
//! the biped part (bits 8 to 12), "no collision" (bit 14), "linked" (bit 15) and the group (high 16
//! bits). No floats.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The layer table (`01267f20`: a 64-bit mask per layer, eight bytes each, read for any layer up to
/// 0x7f as the exe does) and the biped part table (`01268078`: a word per part).
const LAYER_FLAGS: u32 = 0x0126_7f20;
const PART_FLAGS: u32 = 0x0126_8078;
/// A collidable's filter info (+0x1c) and a body's parent (+0xc).
const FILTER_INFO: u32 = 0x1c;
const PARENT: u32 = 0xc;

/// `__allshl(1, layer)`, done in place: the bit of `layer` (its low byte) in a 64-bit mask, none for
/// a shift of 64 or more.
fn layer_bit(layer: u32) -> u64 {
    1u64.checked_shl(layer & 0xff).unwrap_or(0)
}

/// Whether the mask of `layer` in the layer table holds `bit`.
fn layer_mask_has(e: &Engine, layer: u32, bit: u64) -> bool {
    let entry = LAYER_FLAGS.wrapping_add(layer.wrapping_mul(8));
    let mask = u64::from(e.mem.u32(entry)) | u64::from(e.mem.u32(entry.wrapping_add(4))) << 32;
    mask & bit != 0
}

/// Whether the part table's word of `first`'s part holds the bit of `second`'s part.
fn parts_collide(e: &Engine, first: u32, second: u32) -> bool {
    let word = e
        .mem
        .u32(PART_FLAGS.wrapping_add(4 * ((first >> 8) & 0x1f)));
    word & 1u32 << ((second >> 8) & 0x1f) != 0
}

/// `00624070` (unnamed in the engine map, `fastcall` on the address of a filter info word), done in
/// place: whether the info's layer (`0043b4d0`, its low 7 bits) is 8 or 0x1d, a layer with biped
/// parts.
fn has_biped_parts(info: u32) -> bool {
    matches!(info & 0x7f, 8 | 0x1d)
}

// Typed from 00c84740
/// `bhkCollisionFilter::IsCollisionEnabled` (engine map name; `cdecl`, two filter infos): when the
/// layer of `first` is not 0x28 and either has "no collision", false; either group 0, true; both
/// layers 8: the same group and the part table. Otherwise, different groups: the layer table's mask
/// of `first`'s layer holds `second`'s layer; the same group, both linked: that mask holds it and
/// the two parts differ by anything but exactly one; the same group otherwise: both layers have
/// biped parts and the part table.
pub fn is_collision_enabled(e: &mut Engine, first: u32, second: u32) -> bool {
    let layer = first & 0x7f;
    if layer != 0x28 && (first | second) & 0x4000 != 0 {
        return false;
    }
    if first & 0xffff_0000 == 0 || second & 0xffff_0000 == 0 {
        return true;
    }
    let same_group = (first ^ second) & 0xffff_0000 == 0;
    let second_layer = second & 0x7f;
    if layer == 8 && second_layer == 8 {
        return same_group && parts_collide(e, first, second);
    }
    if !same_group {
        return layer_mask_has(e, layer, layer_bit(second_layer));
    }
    if first & second & 0x8000 != 0 {
        if !layer_mask_has(e, layer, layer_bit(second_layer)) {
            return false;
        }
        let parts = ((first >> 8) & 0x1f) as i32 - ((second >> 8) & 0x1f) as i32;
        return parts.abs() != 1;
    }
    has_biped_parts(first) && has_biped_parts(second) && parts_collide(e, first, second)
}

/// [`is_collision_enabled`] of the two infos, stored as a byte at `out`; answers `out`.
fn answer(e: &mut Engine, out: Ptr, first: u32, second: u32) -> Ptr {
    let enabled = typed_call!(FAMILY, 0x00c8_4740, is_collision_enabled(e, first, second));
    e.mem.set_u8(out.addr(), u8::from(enabled));
    out
}

/// The root of a body: its parent chain (+0xc) followed to the end.
fn root_of(e: &Engine, body: u32) -> u32 {
    let mut node = body;
    loop {
        let parent = e.mem.u32(node.wrapping_add(PARENT));
        if parent == 0 {
            return node;
        }
        node = parent;
    }
}

// Typed from 00c84880
/// The filter's test of two collidables (a vtable entry, `thiscall(filter, &result, a, b)`, the
/// filter not read): [`is_collision_enabled`] of their filter infos (+0x1c) as a byte at `out`,
/// which it answers.
pub fn collidables(e: &mut Engine, _this: Ptr, out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    let first = e.mem.u32(a.addr().wrapping_add(FILTER_INFO));
    let second = e.mem.u32(b.addr().wrapping_add(FILTER_INFO));
    answer(e, out, first, second)
}

// Typed from 00c848b0
/// The filter's test of two bodies (a vtable entry, `thiscall(filter, &result, _, a, b, _, _)`):
/// as [`collidables`] with the filter infos of each body's root (the end of its parent chain,
/// `+0xc`), the second's found first.
#[allow(clippy::too_many_arguments)]
pub fn bodies(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    _unused_0: u32,
    a: Ptr,
    b: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> Ptr {
    let second = e.mem.u32(root_of(e, b.addr()).wrapping_add(FILTER_INFO));
    let first = e.mem.u32(root_of(e, a.addr()).wrapping_add(FILTER_INFO));
    answer(e, out, first, second)
}

// Typed from 00c84900
/// The filter's test of a ray against a shape key (a vtable entry, `thiscall(filter, &result,
/// input, _, container, key)`): the ray's filter info (`input + 0x20`) against the one the
/// container's slot +0x10 answers for `key`, as a byte at `out`, which it answers.
pub fn ray_and_shape(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    input: Ptr,
    _unused: u32,
    container: Ptr,
    key: u32,
) -> Ptr {
    let shape_info = e.vcall(container.addr(), 0x10, &args![key]).u32();
    let ray_info = e.mem.u32(input.addr().wrapping_add(0x20));
    answer(e, out, ray_info, shape_info)
}

// Typed from 00c84930
/// The filter's test of a world ray against a collidable (a vtable entry, `thiscall(filter,
/// &result, input, collidable)`): the ray's filter info (`input + 0x24`) against the collidable's,
/// as a byte at `out`, which it answers.
pub fn world_ray(e: &mut Engine, _this: Ptr, out: Ptr, input: Ptr, collidable: Ptr) -> Ptr {
    let ray_info = e.mem.u32(input.addr().wrapping_add(0x24));
    let info = e.mem.u32(collidable.addr().wrapping_add(FILTER_INFO));
    answer(e, out, ray_info, info)
}

// Typed from 0043b4d0
/// A filter info's layer (no map name; `thiscall` on the info's address): its low seven bits.
pub fn layer_of(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr()) & 0x7f
}

// Typed from 00624070
/// Whether a filter info's layer is a biped's (no map name; `fastcall` on the info's address):
/// layer 8 or 0x1d.
pub fn biped_layer(e: &mut Engine, this: Ptr) -> bool {
    has_biped_parts(e.mem.u32(this.addr()))
}
