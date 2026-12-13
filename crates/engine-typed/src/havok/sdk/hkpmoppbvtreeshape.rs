use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STATISTICS_BASE_ARGUMENT: u32 = 0x0126_9c8c;
const STATISTICS_MESH: u32 = 0x010d_0d64;
const STATISTICS_MOPP: u32 = 0x010d_0d5c;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const VTABLE_BV_TREE_BASE: u32 = 0x010d_0d70;
const VTABLE_CONTAINER: u32 = 0x010c_6fd0;
const VTABLE_MOPP_SHAPE: u32 = 0x010d_0dac;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLE_REFERENCED: u32 = 0x0102_e388;
// Typed from 00d54300
pub fn hkp_mopp_bv_tree_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let me = this.addr();
    let child = e.mem.u32(me + 0x34);
    e.vcall(collector.addr(), 0xc, &args![STATISTICS_MESH, child, 0u32]);
    let code = e.mem.u32(me + 0x14);
    e.vcall(collector.addr(), 0xc, &args![STATISTICS_MOPP, code, 0u32]);
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this,
            collector,
            Ptr::new(STATISTICS_BASE_ARGUMENT)
        )
    );
}

// Typed from 00d54440
pub fn hkp_mopp_bv_tree_shape_calc_size_for_spu(
    e: &mut Engine,
    this: Ptr,
    word: u32,
    _unused_2: u32,
) -> u32 {
    let me = this.addr();
    let code = e.mem.u32(me + 0x14);
    if e.mem.u8(code + 0x2c) != 0 {
        return 0xffff_ffff;
    }
    let child = e.mem.u32(me + 0x34);
    let size = e.vcall(child, 0x18, &args![word, 0x100u32]).u32() as i32;
    if !(0..=0x100).contains(&size) {
        return 0xffff_ffff;
    }
    e.mem.set_u32(me + 0x38, size as u32);
    0x40
}

// Typed from 00d54490
pub fn the_base_constructor_copies_the_code_header(
    e: &mut Engine,
    this: Ptr,
    shape_type: u32,
    code: Ptr,
) -> Ptr {
    let me = this.addr();
    let c = code.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 0xc, shape_type);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u8(me + 0x10, 0);
    e.mem.set_u32(me, VTABLE_BV_TREE_BASE);
    e.mem.set_u32(me + 0x14, c);
    e.call(ADD_REFERENCE, &args![code]);
    for word in 0..4 {
        let value = e.mem.u32(c + 0x10 + 4 * word);
        e.mem.set_u32(me + 0x20 + 4 * word, value);
    }
    let first = e.mem.u32(c + 0x20);
    e.mem.set_u32(me + 0x18, first);
    let second = e.mem.u32(c + 0x24);
    e.mem.set_u32(me + 0x1c, second);
    this
}

// Typed from 00d544f0
pub fn the_shape_constructor_wraps_the_base_and_references_the_child(
    e: &mut Engine,
    this: Ptr,
    child: Ptr,
    code: Ptr,
) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00d5_4490,
        crate::havok::sdk::hkpmoppbvtreeshape::the_base_constructor_copies_the_code_header(
            e, this, 10u32, code
        )
    );
    e.mem.set_u32(me, VTABLE_MOPP_SHAPE);
    e.mem.set_u32(me + 0x30, VTABLE_CONTAINER);
    e.mem.set_u32(me + 0x34, child.addr());
    e.call(ADD_REFERENCE, &args![child]);
    this
}

// Typed from 00d548f0
pub fn hk_mopp_bv_tree_shape_base_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let me = this.addr();
    let code = e.mem.u32(me + 0x14);
    e.mem.set_u32(me, VTABLE_BV_TREE_BASE);
    e.call(REMOVE_REFERENCE, &args![code]);
    e.mem.set_u32(me, VTABLE_REFERENCED);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(me + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
