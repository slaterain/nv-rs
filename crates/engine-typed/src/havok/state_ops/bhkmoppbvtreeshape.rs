use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SHAPE_IS_EQUAL: u32 = 0x00c8_bf40;
const BV_TREE_LOAD_BINARY: u32 = 0x00ca_4ec0;
// Typed from 00cc9cf0
pub fn bhk_mopp_bv_tree_shape_is_equal(e: &mut Engine, this: Ptr, other: u32) -> u32 {
    e.call(SHAPE_IS_EQUAL, &args![this, other]).u32()
}

// Typed from 00cca0e0
pub fn bhk_mopp_bv_tree_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.call(BV_TREE_LOAD_BINARY, &args![this, stream]);
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    let word = e.with_stack(4, |e, local| {
        typed_call!(
            FAMILY,
            0x00cf_1270,
            crate::havok::object_ops::bhkstream::bhk_stream_load_binary_ov3(e, stream, local)
        );
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(info + 8, word);
}
