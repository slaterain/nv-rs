use super::layouts::BhkRigidBody;
use engine_core::prelude::*;
const WORLD_OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
fn copy_vector(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}
const COORDINATE_JACK_SIZE: u32 = 0x0105_0c48;
const CREATE_COORDINATE_JACK: u32 = 0x00c5_9200;
const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;
const WORLD_OBJECT_CREATE_DISPLAY_GEOMETRY: u32 = 0x00c8_5d70;
// Typed from 00c8ccc0
pub fn bhk_rigid_body_is_equal(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    other: Ptr<BhkRigidBody>,
) -> bool {
    if !e.call(WORLD_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.get(this, BhkRigidBody::iFlags) == e.get(other, BhkRigidBody::iFlags)
}

// Typed from 00c8d280
pub fn bhk_rigid_body_get_transform(e: &mut Engine, this: Ptr<BhkRigidBody>, out: Ptr) -> Ptr {
    let body = if this.is_null() {
        Ptr::NULL
    } else {
        e.get(this, BhkRigidBody::phkObject)
    };
    if body.is_null() {
        for word in 0..16 {
            e.mem.set_u32(out.addr() + 4 * word, 0);
        }
        for diagonal in [0u32, 0x14, 0x28] {
            e.mem.set_f32(out.addr() + diagonal, 1.0);
        }
    } else {
        for row in 0..4 {
            copy_vector(e, out.addr() + 0x10 * row, body.addr() + 0xf0 + 0x10 * row);
        }
    }
    out
}

// Typed from 00c8d2f0
pub fn bhk_rigid_body_create_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    argument: u32,
) -> u32 {
    let node = e
        .call(WORLD_OBJECT_CREATE_DISPLAY_GEOMETRY, &args![this, argument])
        .u32();
    if node == 0 {
        return 0;
    }
    e.with_stack(0x1c, |e, scratch| {
        let point = scratch.addr();
        let vector = point + 12;
        e.vcall(this.addr(), 0xec, &args![vector]);
        e.call(NI_POINT3_FROM_VECTOR, &args![point, vector]);
        let size = x87_quiet_bits(e.mem.u32(COORDINATE_JACK_SIZE));
        let jack = e.call(CREATE_COORDINATE_JACK, &args![size]).u32();
        if jack != 0 {
            for axis in 0..3 {
                let value = e.mem.u32(point + 4 * axis);
                e.mem.set_u32(jack + 0x58 + 4 * axis, value);
            }
            e.vcall(node, 0xdc, &args![jack, 1u32]);
        }
    });
    node
}
