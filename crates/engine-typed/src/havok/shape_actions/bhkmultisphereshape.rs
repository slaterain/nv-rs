use super::increment_count;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_MULTI_SPHERE_SHAPE: u32 = 0x0126_83dc;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
const VTABLE_MULTI_SPHERE_SHAPE: u32 = 0x0106_6c5c;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_SPHERE_REP_SHAPE);
    increment_count(e, COUNT_SPHERE_REP_SHAPE);
    e.mem.set_u32(object, VTABLE_MULTI_SPHERE_SHAPE);
    increment_count(e, COUNT_MULTI_SPHERE_SHAPE);
}
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const ALLOCATE: u32 = 0x00aa_13e0;

const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const STREAM_LOAD_ARRAY: u32 = 0x00cf_0f40;
// Typed from 00cb78b0
pub fn bhk_multi_sphere_shape_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_MULTI_SPHERE_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(COUNT_MULTI_SPHERE_SHAPE);
    e.mem
        .set_u32(COUNT_MULTI_SPHERE_SHAPE, count.wrapping_sub(1));
    e.call(SPHERE_REP_DESTRUCT, &args![this]);
}

// Typed from 00cb7920
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x14u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00cb79d0
pub fn bhk_multi_sphere_shape_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x14u32]).u32();
    let clone = if block != 0 {
        construct(e, block);
        block
    } else {
        0
    };
    e.vcall(this.addr(), 0xc4, &args![clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    clone
}

// Typed from 00cb7b20
pub fn bhk_multi_sphere_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    if e.mem.u8(stream + 0x1e5) != 1 {
        let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(info + 4)
            )
        );
    }
    e.call(STREAM_LOAD_ARRAY, &args![stream, info + 4]);
}
