//! The small callees the render set-up, the culling walk and the scene's per-frame helpers still
//! called by address each frame (scene lane batch 11): the list position's step
//! (`NiTListBase::GetNext`-style `0057cbe0`) and a simple list's emptiness (`004a4460` over
//! `00822510`), a cell's water bit (`004518e0`), the one-word getters (`00825c00`, `00476c90`,
//! `005585e0`, `00891170`, `007d6bb0`, `00710ab0`), the shared zero vector (`00458b20`), the
//! counted pointer stores of the set-up (`004dc540`, `004a0fd0`, `00c46270`), the culling processes'
//! destructors (`004a0f60`, `00a693e0`) and a float array's (`006db720`), the renderer's frustum
//! width and height (`004dee10`, `004dee70`), the camera viewport copy (`00712e60`), a rendered
//! texture's target group (`00b6b260`), the image space textures (`00ba3770`, `00ba37a0`,
//! `00ba39a0`, `00ba3a00`, `00ba3cb0` with its array store `00ba3aa0`) and a world space's terrain
//! manager (`00586170`, `00586390`).
//!
//! Floats only in two getters, which copy a float through the x87 (`FLD`): a signalling NaN comes
//! back quiet. None of these is wrapped, patched or overridable (the family's guard test).

use super::{helpers, FAMILY};
use crate::dispatch::{self, refs};
use crate::draw;
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// The shared zero vector (`01267e30`) `00458b20` hands out.
const ZERO_VECTOR: u32 = 0x0126_7e30;
/// `NiCullingProcess`'s and `BSCullingProcess`'s vtables.
const NI_CULLING_PROCESS_VTABLE: u32 = 0x0109_c28c;
const BS_CULLING_PROCESS_VTABLE: u32 = 0x0101_e2ec;
/// `BSSimpleArray<float,1024>`'s vtable.
const FLOAT_ARRAY_VTABLE: u32 = 0x0106_cc64;
/// The `NiRTTI` of the rendered texture kind whose target group is chosen by index (`012708e4`).
const INDEXED_TARGET_RTTI: u32 = 0x0127_08e4;
/// The texture manager (`011f91a8`).
const TEXTURE_MANAGER: u32 = 0x011f_91a8;
/// The player's field of view (`+0x670`).
const FIELD_OF_VIEW: u32 = 0x670;

/// The word at `base + offset`.
fn at(e: &Engine, base: u32, offset: u32) -> u32 {
    e.mem.u32(base.wrapping_add(offset))
}

/// `NiRefObject::DecRefCount` done in place, as the exe inlines it: the count (`+4`) down
/// (`InterlockedDecrement`), and at zero the object's `DeleteThis` (vtable +4).
fn release_in_place(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

// Typed from 0057cbe0
/// A list position's step (`thiscall(list, position)`, `RET 4`; the list is not read): the node at
/// the position, the position moved on to the node's next (`+0`), and the address of the node's
/// item (`+8`) answered.
pub fn list_step(e: &mut Engine, _this: Ptr, position: Ptr) -> u32 {
    let node = e.mem.u32(position.addr());
    let next = e.mem.u32(node);
    e.mem.set_u32(position.addr(), next);
    node.wrapping_add(8)
}

// Typed from 00822510
/// Whether the word at `this` equals `value` (`thiscall(this, value)`, `RET 4`): 1 or 0.
pub fn word_equals(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    u32::from(at(e, this.addr(), 0) == value)
}

// Typed from 004a4460
/// A simple list's emptiness (`thiscall(this)`): its tail (`+4`) null and its head null
/// (`00822510(0)`).
pub fn list_is_empty(e: &mut Engine, this: Ptr) -> bool {
    at(e, this.addr(), 4) == 0
        && typed_call!(FAMILY, 0x0082_2510, word_equals(e, this, 0)) & 0xff != 0
}

// Typed from 004518e0
/// Whether a cell has water (`thiscall(cell)`): bit 1 of `cCellFlags` (`+0x24`).
pub fn cell_has_water(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0x24)) & 2 != 0
}

// Typed from 00825c00
/// The word at +0x14 (`thiscall(this)`): a timer's ticks, the camera state's stamp.
pub fn word_at_14(e: &mut Engine, this: Ptr) -> u32 {
    at(e, this.addr(), 0x14)
}

// Typed from 00476c90
/// The word at +0xf8 (`thiscall(this)`).
pub fn word_at_f8(e: &mut Engine, this: Ptr) -> u32 {
    at(e, this.addr(), 0xf8)
}

// Typed from 005585e0
/// The object of the counted pointer at +8 (`thiscall(this)`, `00559450`).
pub fn held_at_8(e: &mut Engine, this: Ptr) -> u32 {
    let slot = this.addr().wrapping_add(8);
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 00891170
/// The member at +0x20 (`thiscall(this)`): its address.
pub fn member_at_20(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x20)
}

// Typed from 007d6bb0
/// The member at +0x14 (`thiscall(this)`): its address.
pub fn member_at_14(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(0x14)
}

// Typed from 00710ab0
/// The float at +0x670 (`thiscall(this)`, through `FLD`): the player's field of view.
pub fn float_at_670(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD_OF_VIEW)))
}

// Typed from 00458b20
/// The shared zero vector (no argument).
pub fn zero_vector(_e: &mut Engine) -> Ptr {
    Ptr::new(ZERO_VECTOR)
}

// Typed from 004dc540
/// The counted pointer at +8 takes `value` (`thiscall(this, value)`, `RET 4`; `0066b0d0`).
pub fn assign_at_8(e: &mut Engine, this: Ptr, value: Ptr) {
    let slot = this.byte_add(8);
    typed_call!(FAMILY, 0x0066_b0d0, helpers::pointer_assign(e, slot, value));
}

// Typed from 004a0fd0
/// A culling process's accumulator (`+0xc4`, a counted pointer) set (`thiscall(this, accumulator)`,
/// `RET 4`; `0066b0d0`).
pub fn set_accumulator(e: &mut Engine, this: Ptr, accumulator: Ptr) {
    let slot = this.byte_add(0xc4);
    typed_call!(
        FAMILY,
        0x0066_b0d0,
        helpers::pointer_assign(e, slot, accumulator)
    );
}

// Typed from 00c46270
/// A counted pointer's assignment from another (`thiscall(this, other)`, `RET 4`): when they hold
/// different objects, the old one released and the other's stored and counted, the counts in place
/// as the exe inlines them. Returns `this`.
pub fn pointer_assign_from(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let slot = this.addr();
    if at(e, slot, 0) != at(e, other.addr(), 0) {
        let old = at(e, slot, 0);
        if old != 0 {
            release_in_place(e, old);
        }
        let new = at(e, other.addr(), 0);
        e.mem.set_u32(slot, new);
        let held = at(e, slot, 0);
        if held != 0 {
            interlocked_increment(e, held.wrapping_add(4));
        }
    }
    this
}

// Typed from 00a693e0
/// `NiCullingProcess`'s vtable put back (`thiscall(this)`): the last step of the culling
/// processes' destructors.
pub fn culling_process_base(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_CULLING_PROCESS_VTABLE);
}

// Typed from 004a0f60
/// `BSCullingProcess::~BSCullingProcess` (Xbox PDB; `thiscall(this)`): its vtable, the accumulator
/// (`+0xc4`) released (`0045cec0`), then the base's (`00a693e0`). Nothing under the C++ `try`
/// throws.
pub fn culling_process_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BS_CULLING_PROCESS_VTABLE);
    let accumulator = this.byte_add(0xc4);
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        refs::release_held(e, accumulator)
    );
    typed_call!(FAMILY, 0x00a6_93e0, culling_process_base(e, this));
}

// Typed from 006db720
/// `BSSimpleArray<float,1024>`'s destructor body (`thiscall(this)`): its vtable, then the array
/// cleared with its buffer freed (`008454f0(1)`).
pub fn float_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FLOAT_ARRAY_VTABLE);
    typed_call!(dispatch::FAMILY, 0x0084_54f0, refs::array_clear(e, this, 1));
}

/// The renderer's target (`this`'s vtable +0xc8) and its first buffer (that object's vtable +0xb0
/// with 0): null when either answers null.
fn renderer_buffer(e: &mut Engine, this: Ptr) -> u32 {
    let target = e.vcall(this.addr(), 0xc8, &args![]).u32();
    if target == 0 {
        return 0;
    }
    e.vcall(target, 0xb0, &args![0u32]).u32()
}

// Typed from 004dee10
/// The width the renderer sizes its frustum by (`thiscall(this)`): the buffer's word at +8
/// (`0044ddc0`), 0 without one.
pub fn renderer_width(e: &mut Engine, this: Ptr) -> u32 {
    let buffer = renderer_buffer(e, this);
    if buffer == 0 {
        return 0;
    }
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, buffer))
}

// Typed from 004dee70
/// The height (`thiscall(this)`): the buffer's word at +0xc (`0084e3a0`), 0 without one.
pub fn renderer_height(e: &mut Engine, this: Ptr) -> u32 {
    let buffer = renderer_buffer(e, this);
    if buffer == 0 {
        return 0;
    }
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer))
}

// Typed from 00712e60
/// The camera's viewport (`+0x100`) set from a rectangle's four words (`thiscall(this, rect)`,
/// `RET 4`; left, right, top, bottom).
pub fn set_viewport(e: &mut Engine, this: Ptr, rect: Ptr) {
    let to = this.addr().wrapping_add(0x100);
    for i in 0..4u32 {
        let word = at(e, rect.addr(), 4 * i);
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

// Typed from 00b6b260
/// A rendered texture's render target group (`thiscall(this)`; the engine map's
/// `BSRenderedTexture::StopOffscreen`): 0 for a null texture; when its object at +0x30 is of the
/// indexed kind (`GetRTTI`, vtable +8, answering `012708e4`), the group at `+8 + 4 index` with the
/// object's index (`+0x48`); otherwise the group at +8.
pub fn render_target_group(e: &mut Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let object = at(e, this.addr(), 0x30);
    if object != 0 && e.vcall(object, 8, &args![]).u32() == INDEXED_TARGET_RTTI {
        let index = at(e, at(e, this.addr(), 0x30), 0x48);
        return at(e, this.addr(), 8u32.wrapping_add(index.wrapping_mul(4)));
    }
    at(e, this.addr(), 8)
}

// Typed from 00ba3770
/// `ImageSpaceTexture::GetRenderedTexture` (Xbox PDB; `thiscall(this)`): the texture (`+4`) when
/// the rendered byte (`+1`) is set, otherwise null.
pub fn rendered_texture_of(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u8(this.addr().wrapping_add(1)) != 0 {
        at(e, this.addr(), 4)
    } else {
        0
    }
}

// Typed from 00ba37a0
/// `ImageSpaceTexture::SetTexture` (Xbox PDB; `thiscall(this, texture)`, `RET 4`): the counted
/// texture (`+4`) takes `texture` (the old one released, the new one counted, nothing when they are
/// the same), and the rendered byte (`+1`) is set.
pub fn set_texture(e: &mut Engine, this: Ptr, texture: u32) {
    let old = at(e, this.addr(), 4);
    if old != texture {
        if old != 0 {
            release_in_place(e, old);
        }
        e.mem.set_u32(this.addr().wrapping_add(4), texture);
        if texture != 0 {
            interlocked_increment(e, texture.wrapping_add(4));
        }
    }
    e.mem.set_u8(this.addr().wrapping_add(1), 1);
}

// Typed from 00ba39a0
/// `ImageSpaceTexture::ReturnRenderedTexture` (Xbox PDB; `thiscall(this)`): nothing unless the
/// borrowed byte (`+2`) is set; else it is cleared, the rendered texture (as `00ba3770`, inlined)
/// handed back to the texture manager (`00b6da10`), the counted texture released and cleared, and
/// the rendered byte, the filter mode (`+8`) and the clamp mode (`+0xc`) cleared.
pub fn return_rendered_texture(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(2)) == 0 {
        return;
    }
    e.mem.set_u8(base.wrapping_add(2), 0);
    let rendered = if e.mem.u8(base.wrapping_add(1)) != 0 {
        at(e, base, 4)
    } else {
        0
    };
    let manager = e.mem.u32(TEXTURE_MANAGER);
    e.call(0x00b6_da10, &args![manager, rendered]);
    let held = at(e, base, 4);
    if held != 0 {
        release_in_place(e, held);
        e.mem.set_u32(base.wrapping_add(4), 0);
    }
    e.mem.set_u8(base.wrapping_add(1), 0);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
}

// Typed from 00ba3a00
/// `ImageSpaceTexture::~ImageSpaceTexture` (Xbox PDB; `thiscall(this)`): a borrowed texture handed
/// back first (`00ba39a0`); then the counted texture released and cleared, and the member's own
/// destructor releases what it holds after that (it reads the member again, which is null by
/// then). Nothing under the C++ `try` throws.
pub fn image_space_texture_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(2)) != 0 {
        typed_call!(FAMILY, 0x00ba_39a0, return_rendered_texture(e, this));
    }
    let held = at(e, base, 4);
    if held != 0 {
        release_in_place(e, held);
        e.mem.set_u32(base.wrapping_add(4), 0);
    }
    let held = at(e, base, 4);
    if held != 0 {
        release_in_place(e, held);
    }
}

// Typed from 00ba3aa0
/// An array of counted textures' store (`thiscall(this, index, value)`, `RET 8`; `value` is the
/// address of the word to store): a slot at or past the 16-bit size (`+0xa`) makes the size
/// `index + 1`; the 16-bit count of non-null slots (`+0xc`) goes up when a null slot (one past the
/// old size is null) takes a non-null word and down when a non-null one takes null; the word is
/// stored in the elements (`+4`).
pub fn texture_array_set_at(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    let base = this.addr();
    let size = u32::from(e.mem.u16(base.wrapping_add(0xa)));
    let slot = |e: &Engine| at(e, base, 4).wrapping_add(index.wrapping_mul(4));
    let was_null = if index >= size {
        // The size is the low 16 bits of `index + 1`, as the exe stores DX.
        let [low, high, _, _] = index.wrapping_add(1).to_le_bytes();
        e.mem
            .set_u16(base.wrapping_add(0xa), u16::from_le_bytes([low, high]));
        true
    } else {
        e.mem.u32(slot(e)) == 0
    };
    let count = e.mem.u16(base.wrapping_add(0xc));
    let word = at(e, value.addr(), 0);
    if word != 0 && was_null {
        e.mem.set_u16(base.wrapping_add(0xc), count.wrapping_add(1));
    } else if word == 0 && !was_null {
        e.mem.set_u16(base.wrapping_add(0xc), count.wrapping_sub(1));
    }
    let word = at(e, value.addr(), 0);
    e.mem.set_u32(slot(e), word);
}

// Typed from 00ba3cb0
/// `ImageSpaceEffect::SetTexture` (engine map; `thiscall(this, index, texture, camera)`, `RET 0xc`):
/// the texture stored in slot `index` of the textures (`+0x28`, `00ba3aa0`, given the address of
/// the texture's word) and, when that word holds a texture, the texture's camera set (`00d47a40`).
pub fn effect_set_texture(e: &mut Engine, this: Ptr, index: u32, texture: u32, camera: u32) {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), texture);
        let textures = this.byte_add(0x28);
        typed_call!(
            FAMILY,
            0x00ba_3aa0,
            texture_array_set_at(e, textures, index, word)
        );
        let texture = e.mem.u32(word.addr());
        if texture != 0 {
            typed_call!(
                draw::FAMILY,
                0x00d4_7a40,
                draw::packet::set_camera(e, Ptr::new(texture), camera)
            );
        }
    });
}

// Typed from 00586390
/// The parent world space when this one uses its parent's value `which` (`thiscall(this, which)`,
/// `RET 4`; `00586340`), the parent (`+0x70`) too when there is none; otherwise 0.
pub fn parent_using(e: &mut Engine, this: Ptr, which: i32) -> u32 {
    if at(e, this.addr(), 0x70) != 0
        && e.call(0x0058_6340, &args![this, which as u32]).u32() & 0xff == 0
    {
        return 0;
    }
    at(e, this.addr(), 0x70)
}

// Typed from 00586170
/// `TESWorldSpace::GetTerrainManager` (Xbox PDB; `thiscall(this)`): the parent's when this world
/// space uses its parent's terrain (`00586390(1)`, asked twice as the exe does), otherwise its own
/// (`+0x3c`).
pub fn terrain_manager(e: &mut Engine, this: Ptr) -> u32 {
    if typed_call!(FAMILY, 0x0058_6390, parent_using(e, this, 1)) != 0 {
        let parent = typed_call!(FAMILY, 0x0058_6390, parent_using(e, this, 1));
        return typed_call!(FAMILY, 0x0058_6170, terrain_manager(e, Ptr::new(parent)));
    }
    at(e, this.addr(), 0x3c)
}
