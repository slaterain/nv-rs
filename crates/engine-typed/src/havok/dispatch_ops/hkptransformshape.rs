use super::layouts::HkpTransformShape;
use engine_core::prelude::*;
const QUATERNION_SET: u32 = 0x00cb_26e0;
const TRANSFORM: u32 = 0x30;
// Typed from 00cf5950
pub fn set_transform_copies_the_matrix_and_sets_the_quaternion(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    transform: Ptr,
) {
    for offset in [0u32, 0x10, 0x20, 0x30] {
        let vector = e.mem.bytes(transform.addr() + offset, 0x10);
        e.mem.write(this.addr() + TRANSFORM + offset, &vector);
    }
    e.call(
        QUATERNION_SET,
        &args![this.addr() + 0x20, this.addr() + TRANSFORM],
    );
}
