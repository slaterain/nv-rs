//! `SkyObject`, the base of the sky's parts: a vtable and the part's root node.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::FAMILY;
use crate::{animation, crt, dispatch, draw_f, scene};

/// `SkyObject`'s vtable (`0104f0f8`).
const SKY_OBJECT_VTABLE: u32 = 0x0104_f0f8;
/// The two node flag setters `Initialize` calls with 1 (`004902f0`, `00635fe0`).
const NODE_SET_FLAG_004902F0: u32 = 0x0049_02f0;
const NODE_SET_FLAG_00635FE0: u32 = 0x0063_5fe0;

/// `NiPointer<T>::get` on the pointer at `slot`.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn pointer_init(e: &mut Engine, slot: u32) -> Ptr {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(slot), Ptr::new(0))
    )
}

fn pointer_assign(e: &mut Engine, slot: u32, object: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(object))
    );
}

fn pointer_destruct(e: &mut Engine, slot: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(slot))
    );
}

// Typed from 0063f830
/// `SkyObject::SkyObject`: the vtable, `spRoot` constructed from 0 and assigned 0. Answers
/// `this`.
pub fn sky_object_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, SKY_OBJECT_VTABLE);
    pointer_init(e, base + 4);
    pointer_assign(e, base + 4, 0);
    this
}

// Typed from 0063f8d0
/// `SkyObject::~SkyObject`: the vtable, `spRoot` assigned 0, then its `NiPointer` destructor.
pub fn sky_object_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SKY_OBJECT_VTABLE);
    pointer_assign(e, base + 4, 0);
    pointer_destruct(e, base + 4);
}

// Typed from 0063f940
/// `SkyObject::Initialize`: a new `NiNode` (0xac bytes, no children; 0 when the allocation
/// fails) as `spRoot`, the two flag setters with 1 on it, and the parent's vtable slot +0xdc
/// with (root, 1).
pub fn sky_object_initialize(e: &mut Engine, this: Ptr, parent: u32) {
    let base = this.addr();
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xacu32));
    let node = if block != 0 {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, Ptr::new(block), 0u32)
        )
        .addr()
    } else {
        0
    };
    pointer_assign(e, base + 4, node);
    let root = pointer_get(e, base + 4);
    e.call(NODE_SET_FLAG_004902F0, &args![root, 1u32]);
    let root = pointer_get(e, base + 4);
    e.call(NODE_SET_FLAG_00635FE0, &args![root, 1u32]);
    let root = pointer_get(e, base + 4);
    e.vcall(parent, 0xdc, &args![root, 1u32]);
}

// Typed from 0063f8a0
/// The `SkyObject` scalar deleting destructor: the destructor, then `00401030` frees `this`
/// when bit 0 of `flags` is set. Answers `this`.
pub fn sky_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0063_f8d0, sky_object_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_f830, sky_object_construct(Ptr) -> Ptr),
        entry!(0x0063_f8d0, sky_object_destructor(Ptr)),
        entry!(0x0063_f940, sky_object_initialize(Ptr, u32)),
        entry!(
            0x0063_f8a0,
            sky_object_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
    ]
}
