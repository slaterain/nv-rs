//! The small shared helpers the render set-up, the culling walk and the scene graph's update call by
//! address each frame (folded templates and getters of the exe): the list walks' step and empty test
//! (`0057cbe0`, `0076b610`), the counted pointer's copy and assignment (`00559a40`, `0066b0d0`) and
//! two of its embedded readers (`0056c7f0`, `004b6e70`), a growing array's next slot with its full
//! test and next capacity (`00761540`, `00438b90`, `009a3910`), the per-thread heap context's scope
//! (`00404eb0`, `00404ee0` over `00404f00`, `00404f70`, `00404f30`, `00404f50`), the reference a
//! scene node belongs to (`TESObjectREFR::FindReferenceFor3D` `0056f930`), a rendered texture's
//! texture (`BSRenderedTexture::GetTexture` `004bc320`), a blend interpolator's entry
//! (`NiBlendInterpolator::GetInterpolator` `00495d50`), and the one-word getters the set-up asks: a
//! cell's water bit (`004518e0`), a cell object's word at +0xac (`004f9bf0`), a triangle shape's
//! triangle list and class (`00a7b850`, `00a7b860`); and the empty body the stream passes share
//! (`00a89af0`).
//!
//! No floats. The counted pointer's add and release are the dispatch family's (`0040f6e0`,
//! `00401970`, `0045cec0`), the embedded reader `00559450` engine-core's leaf (with JIP LN's null
//! check). None of these is wrapped, patched or overridable (the scene family's guard test).

use super::FAMILY;
use crate::dispatch::{self, refs};
use crate::extra_data::{self, arrays};
use crate::ai;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `NiTriShapeData`'s `NiRTTI` record.
const TRI_SHAPE_DATA_RTTI: u32 = 0x011f_4a88;
/// The player (`011dea3c`), whose first-person root answers for itself in `FindReferenceFor3D`.
const PLAYER: u32 = 0x011d_ea3c;
/// The form type of the base objects whose references look further up for their owner.
const SEARCH_FURTHER_TYPE: u32 = 0x29;
/// The thread block's heap context word.
const HEAP_CONTEXT: u32 = 0x2b4;

/// The word at `base + offset`.
fn at(e: &Engine, base: u32, offset: u32) -> u32 {
    e.mem.u32(base.wrapping_add(offset))
}

/// The counted pointer's embedded reader (`00559450`, engine-core's leaf).
fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 0057cbe0
/// A list walk's step (`thiscall(this, position)`, `RET 4`; `this` not read): the node at
/// `*position` steps it to the node's next (`*node`) and answers the node's item (`node + 8`).
pub fn list_step(e: &mut Engine, _this: Ptr, position: Ptr) -> u32 {
    let node = e.mem.u32(position.addr());
    let item = node.wrapping_add(8);
    let next = e.mem.u32(node);
    e.mem.set_u32(position.addr(), next);
    item
}

// Typed from 0076b610
/// Whether the word at +8 is zero (`thiscall(this)`): a list or queue with nothing in it.
pub fn word_8_is_zero(e: &mut Engine, this: Ptr) -> bool {
    at(e, this.addr(), 8) == 0
}

// Typed from 004f9bf0
/// The word at +0xac (`thiscall(this)`).
pub fn word_at_ac(e: &mut Engine, this: Ptr) -> u32 {
    at(e, this.addr(), 0xac)
}

// Typed from 0056c7f0
/// The object of the counted pointer at +0x2c (`thiscall(this)`, `00559450`).
pub fn held_at_2c(e: &mut Engine, this: Ptr) -> u32 {
    held(e, this.addr().wrapping_add(0x2c))
}

// Typed from 004b6e70
/// The object of the counted pointer at +0x13c (`thiscall(this)`, `00559450`).
pub fn held_at_13c(e: &mut Engine, this: Ptr) -> u32 {
    held(e, this.addr().wrapping_add(0x13c))
}

// Typed from 00559a40
/// `NiPointer`'s copy constructor (`thiscall(this, other)`, `RET 4`): `other`'s object into `this`,
/// counted (`0040f6e0`) when not null. Returns `this`.
pub fn pointer_copy(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let object = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), object);
    if object != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_f6e0,
            refs::add_reference(e, Ptr::new(object))
        );
    }
    this
}

// Typed from 0066b0d0
/// `NiPointer`'s assignment from an object (`thiscall(this, object)`, `RET 4`): nothing when it
/// already holds it; otherwise the held object released (`00401970`) if any, the new one stored and
/// counted (`0040f6e0`) if not null. Returns `this`.
pub fn pointer_assign(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    let slot = this.addr();
    let old = e.mem.u32(slot);
    if old == object.addr() {
        return this;
    }
    if old != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1970,
            refs::release(e, Ptr::new(old))
        );
    }
    e.mem.set_u32(slot, object.addr());
    if !object.is_null() {
        typed_call!(
            dispatch::FAMILY,
            0x0040_f6e0,
            refs::add_reference(e, Ptr::new(object.addr()))
        );
    }
    this
}

// Typed from 004518e0
/// Whether a cell's "has water" bit (bit 1 of its flags byte, +0x24) is set (`thiscall(cell)`).
pub fn cell_has_water(e: &mut Engine, cell: Ptr) -> bool {
    e.mem.u8(cell.addr().wrapping_add(0x24)) & 2 != 0
}

// Typed from 00a7b850
/// `NiTriShapeData::GetTriList` (Xbox PDB; `thiscall(this)`): the triangle list (+0x48).
pub fn tri_list(e: &mut Engine, this: Ptr) -> u32 {
    at(e, this.addr(), 0x48)
}

// Typed from 00a7b860
/// `NiTriShapeData::GetRTTI` (Xbox PDB; `thiscall(this)`): the class's `NiRTTI` record.
pub fn tri_shape_data_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRI_SHAPE_DATA_RTTI)
}

// Typed from 00495d50
/// `NiBlendInterpolator::GetInterpolator` (Xbox PDB; `thiscall(this, index)`, `RET 4`): the single
/// interpolator (+0x18) when the blend holds exactly one (byte +0xe is 1) at that index (byte +0xf);
/// otherwise the counted pointer at the start of the 0x18-byte item `index` of the items (+0x14).
pub fn blend_interpolator_at(e: &mut Engine, this: Ptr, index: u8) -> Ptr {
    let t = this.addr();
    if e.mem.u8(t.wrapping_add(0xe)) == 1 && index == e.mem.u8(t.wrapping_add(0xf)) {
        return Ptr::new(at(e, t, 0x18));
    }
    let item = (u32::from(index) * 0x18).wrapping_add(at(e, t, 0x14));
    Ptr::new(held(e, item))
}

// Typed from 00a89af0
/// The empty body the stream passes share (`thiscall(this, stream)`, `RET 4`).
pub fn nothing(_e: &mut Engine, _this: Ptr, _stream: u32) {}

// Typed from 00438b90
/// Whether a growing array is full (`thiscall(this)`): its count (+8) equals its capacity (+0xc).
pub fn array_is_full(e: &mut Engine, this: Ptr) -> bool {
    at(e, this.addr(), 8) == at(e, this.addr(), 0xc)
}

// Typed from 009a3910
/// A growing array's next capacity (`thiscall(this)`): its capacity (+0xc) doubled up to 0x400, plus
/// 0x400 above it.
pub fn array_next_capacity(e: &mut Engine, this: Ptr) -> u32 {
    let capacity = at(e, this.addr(), 0xc);
    if capacity < 0x401 {
        capacity << 1
    } else {
        capacity.wrapping_add(0x400)
    }
}

// Typed from 00761540
/// A growing array's next slot (`BSSimpleArray`, folded; `thiscall(this)`): when full
/// ([`array_is_full`]), a first buffer of 4 from the array's allocator (vtable +4) without a capacity,
/// otherwise the buffer moved to the next capacity ([`array_next_capacity`], `0042fc00`, the extra
/// data family's) and the capacity set; then the count (+8) one more. Answers the new slot's index.
pub fn array_add_slot(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    if typed_call!(FAMILY, 0x0043_8b90, array_is_full(e, this)) {
        if at(e, t, 0xc) == 0 {
            let buffer = e.vcall(t, 4, &args![4u32]).u32();
            e.mem.set_u32(t.wrapping_add(4), buffer);
            e.mem.set_u32(t.wrapping_add(0xc), 4);
        } else {
            let capacity = typed_call!(FAMILY, 0x009a_3910, array_next_capacity(e, this));
            let count = at(e, t, 8);
            typed_call!(
                extra_data::FAMILY,
                0x0042_fc00,
                arrays::reallocate_buffer(e, t, capacity, count)
            );
            e.mem.set_u32(t.wrapping_add(0xc), capacity);
        }
    }
    let count = at(e, t, 8).wrapping_add(1);
    e.mem.set_u32(t.wrapping_add(8), count);
    count.wrapping_sub(1)
}

// Typed from 00404f50
/// The running thread's heap context (`cdecl()`): the word at +0x2b4 of its thread block.
pub fn heap_context(e: &mut Engine) -> u32 {
    let block = e.tls();
    at(e, block, HEAP_CONTEXT)
}

// Typed from 00404f30
/// The running thread's heap context set (`cdecl(value)`).
pub fn set_heap_context(e: &mut Engine, value: u32) {
    let block = e.tls();
    e.mem.set_u32(block.wrapping_add(HEAP_CONTEXT), value);
}

// Typed from 00404f00
/// A heap context scope's start (`thiscall(this, value, mode, source, line)`, `RET 0x10`; only
/// `value` is read): the running context kept in the scope, `value` made the running one.
pub fn scope_start(e: &mut Engine, this: Ptr, value: u32, _mode: u8, _source: u32, _line: u32) {
    let previous = typed_call!(FAMILY, 0x0040_4f50, heap_context(e));
    e.mem.set_u32(this.addr(), previous);
    typed_call!(FAMILY, 0x0040_4f30, set_heap_context(e, value));
}

// Typed from 00404eb0
/// A heap context scope's constructor (`thiscall(this, value, mode, source, line)`, `RET 0x10`):
/// [`scope_start`]. Returns `this`.
pub fn scope_enter(e: &mut Engine, this: Ptr, value: u32, mode: u8, source: u32, line: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0040_4f00,
        scope_start(e, this, value, mode, source, line)
    );
    this
}

// Typed from 00404f70
/// A heap context scope's end (`thiscall(this)`): the context it kept made the running one again.
pub fn scope_restore(e: &mut Engine, this: Ptr) {
    let kept = e.mem.u32(this.addr());
    typed_call!(FAMILY, 0x0040_4f30, set_heap_context(e, kept));
}

// Typed from 00404ee0
/// A heap context scope's destructor (`thiscall(this)`): [`scope_restore`].
pub fn scope_leave(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0040_4f70, scope_restore(e, this));
}

// Typed from 004bc320
/// `BSRenderedTexture::GetTexture` (Xbox PDB; `thiscall(this, index)`, `RET 4`): the texture in the
/// counted pointer at `+0x30 + 4 index` (`00559450`). Without a texture object the slot is a counted
/// pointer local made empty (`00633c90(0)`), read, and destroyed (`0045cec0`) behind the C++ `try`
/// (nothing under it throws).
pub fn rendered_texture(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if !this.is_null() {
        let slot = this
            .addr()
            .wrapping_add(0x30)
            .wrapping_add(index.wrapping_mul(4));
        return held(e, slot);
    }
    e.with_stack(4, |e, local| {
        let slot = e.call(0x0063_3c90, &args![local, 0u32]).u32();
        let texture = held(e, slot);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            refs::release_held(e, local)
        );
        texture
    })
}

// Typed from 0056f930
/// `TESObjectREFR::FindReferenceFor3D` (Xbox PDB; `cdecl(node)`): up the node's parents (`+0x18`,
/// `009611e0`) for the reference it belongs to. The player's first-person root (`00950bb0(player,
/// 1)`) answers the player; a node whose user data (vtable +0x10) has a reference (`+0xcc`,
/// `009ad610`) answers it, or, when that reference's base object (`+0x20`, `007af430`) is of form
/// type 0x29 (`00401170`), what the search from the node's parent finds if it finds one. 0 when
/// nothing owns the node.
pub fn reference_for_3d(e: &mut Engine, node: u32) -> u32 {
    let first_person = if e.mem.u32(PLAYER) != 0 {
        let player = e.mem.u32(PLAYER);
        e.call(0x0095_0bb0, &args![player, 1u32]).u32()
    } else {
        0
    };
    let mut current = node;
    let mut found = 0;
    while current != 0 {
        if current == first_person {
            return e.mem.u32(PLAYER);
        }
        let owner = e.vcall(current, 0x10, &args![]).u32();
        if owner != 0 {
            found = typed_call!(
                dispatch::FAMILY,
                0x009a_d610,
                refs::word_cc(e, Ptr::new(owner))
            )
            .addr();
            if found != 0 {
                if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, found)) != 0 {
                    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, found));
                    if e.call(0x0040_1170, &args![base]).u32() == SEARCH_FURTHER_TYPE {
                        let parent = typed_call!(
                            ai::FAMILY,
                            0x0096_11e0,
                            ai::actor_frame::word_at_18(e, Ptr::new(current))
                        );
                        let further =
                            typed_call!(FAMILY, 0x0056_f930, reference_for_3d(e, parent));
                        if further != 0 {
                            found = further;
                        }
                    }
                }
                return found;
            }
        }
        current = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(current))
        );
    }
    found
}
