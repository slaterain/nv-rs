use super::layouts::BhkNiTriStripsShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn construct(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this.cast()));
    e.mem.set_u32(this.addr(), BASE_VTABLE_SERIALIZABLE);
    e.set(this, BhkNiTriStripsShape::pInfo, Ptr::NULL);
    e.set(this, BhkNiTriStripsShape::eMaterial, 0);
    let count = e.mem.u32(SERIALIZABLE_COUNT);
    e.mem.set_u32(SERIALIZABLE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this.addr(), BASE_VTABLE_SHAPE);
    let count = e.mem.u32(SHAPE_COUNT);
    e.mem.set_u32(SHAPE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_add(1));
}
const BASE_VTABLE_SERIALIZABLE: u32 = 0x0103_0bf4;
const BASE_VTABLE_SHAPE: u32 = 0x010c_44e4;
const OBJECT_COUNT: u32 = 0x0126_82e4;
const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
const SHAPE_COUNT: u32 = 0x0126_86d0;
const VTABLE: u32 = 0x010c_771c;
fn empty_cinfo_arrays(e: &mut Engine, base: u32, last_first: bool) {
    let order: Vec<u32> = if last_first {
        (0..12).rev().collect()
    } else {
        (0..12).collect()
    };
    for k in order {
        let element_size = if k == 4 { 1 } else { 4 };
        empty_hk_array(e, base + 0x24 + 12 * k, element_size);
    }
}
fn empty_hk_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = havok_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff) * element_size],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn havok_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00ca6670
pub fn constructor_function_builds_a_shape_or_returns_null(
    e: &mut Engine,
) -> Ptr<BhkNiTriStripsShape> {
    let block = e
        .call(OPERATOR_NEW, &args![0x14u32])
        .ptr::<BhkNiTriStripsShape>();
    if block.is_null() {
        return Ptr::NULL;
    }
    construct(e, block);
    block
}

// Typed from 00ca7310
pub fn mesh_block_initialiser_and_destructor_work_on_twelve_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    for offset in [0x10u32, 0x14, 0x18, 0x1c] {
        e.mem.set_f32(base + offset, 0.0);
    }
    for k in 0..12 {
        let array = base + 0x24 + 12 * k;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }
}

// Typed from 00ca73c0
pub fn mesh_block_destructor_frees_owned_arrays_last_first(e: &mut Engine, this: Ptr) {
    empty_cinfo_arrays(e, this.addr(), true);
}
