use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
const COUNT_MALLEABLE: u32 = 0x0126_830c;
const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
const CAPSULE_SHAPE_INIT: u32 = 0x00ca_b0e0;
const COUNT_CAPSULE_SHAPE: u32 = 0x0126_8324;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const VTABLE_CAPSULE_SHAPE: u32 = 0x0106_6e2c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;
const CINFO_ARRAY_FREE_SLOT: u32 = 0x010c_8d08;
const VTABLE_CINFO_ARRAY: u32 = 0x010c_8d00;
fn free_static_array_buffer(e: &mut Engine, array: u32, slot: u32) {
    let buffer = e.mem.u32(array + ARRAY_BUFFER);
    if buffer != 0 {
        let routine = e.mem.u32(slot);
        e.call(routine, &args![array, buffer]);
        e.mem.set_u32(array + ARRAY_BUFFER, 0);
        e.mem.set_u32(array + 0xc, 0);
        e.mem.set_u32(array + ARRAY_SIZE, 0);
    }
}
const ARRAY_BUFFER: u32 = 4;
const ARRAY_SIZE: u32 = 8;
const TYPE_ARRAY_FREE_SLOT: u32 = 0x010c_8d1c;
const VTABLE_TYPE_ARRAY: u32 = 0x010c_8d14;
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;
const FIXED_STRING_DEFAULT: u32 = 0x0109_b220;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const VTABLE_TEMPLATE_DATA: u32 = 0x010c_8d3c;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
fn free_array_buffer(e: &mut Engine, array: u32, buffer: u32) {
    e.vcall(array, 8, &args![buffer]);
    e.mem.set_u32(array + ARRAY_BUFFER, 0);
    e.mem.set_u32(array + 0xc, 0);
    e.mem.set_u32(array + ARRAY_SIZE, 0);
}
const EXTRA_DATA_CONSTRUCT: u32 = 0x00a7_b2e0;
const VTABLE_TEMPLATE: u32 = 0x010c_8dcc;
const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;
// Typed from 00cb99a0
pub fn builds_a_constraint_from_the_holder(e: &mut Engine, this: Ptr, holder: u32) -> Ptr {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    let adjusted = if holder == 0 { 0 } else { holder + 4 };
    e.call(CONSTRAINT_INIT, &args![this, adjusted]);
    count_up(e, COUNT_CONSTRAINT);
    this
}

// Typed from 00cb9a10
pub fn builds_a_malleable_constraint_from_the_holder(
    e: &mut Engine,
    this: Ptr,
    holder: u32,
) -> Ptr {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    count_up(e, COUNT_CONSTRAINT);
    e.mem.set_u32(this.addr(), VTABLE_MALLEABLE);
    let adjusted = if holder == 0 { 0 } else { holder + 4 };
    e.call(CONSTRAINT_INIT, &args![this, adjusted]);
    count_up(e, COUNT_MALLEABLE);
    this
}

// Typed from 00cb9a90
pub fn builds_a_capsule_shape_from_two_points_and_a_radius(
    e: &mut Engine,
    this: Ptr,
    vertex_a: Ptr,
    vertex_b: Ptr,
    radius: f32,
) -> Ptr {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(this.addr(), VTABLE_SHAPE);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    count_up(e, COUNT_SHAPE);
    e.mem.set_u32(this.addr(), VTABLE_SPHERE_REP_SHAPE);
    count_up(e, COUNT_SPHERE_REP_SHAPE);
    e.mem.set_u32(this.addr(), VTABLE_CONVEX_SHAPE);
    count_up(e, COUNT_CONVEX_SHAPE);
    let radius = x87_quiet_bits(radius.to_bits());
    e.mem.set_u32(this.addr(), VTABLE_CAPSULE_SHAPE);
    count_up(e, COUNT_CAPSULE_SHAPE);
    e.call(CAPSULE_SHAPE_INIT, &args![this, vertex_a, vertex_b, radius]);
    this
}

// Typed from 00cb9b80
pub fn builds_a_ragdoll_constraint_from_the_holder(e: &mut Engine, this: Ptr, holder: u32) -> Ptr {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    count_up(e, COUNT_CONSTRAINT);
    e.mem.set_u32(this.addr(), VTABLE_RAGDOLL_CONSTRAINT);
    let adjusted = if holder == 0 { 0 } else { holder + 4 };
    e.call(CONSTRAINT_INIT, &args![this, adjusted]);
    count_up(e, COUNT_RAGDOLL_CONSTRAINT);
    this
}

// Typed from 00cb9d50
pub fn clears_the_pointer_slots(e: &mut Engine, _this: Ptr, pointers: u32, count: u32) {
    let mut slot = pointers;
    let mut left = count;
    while left != 0 {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
        }
        slot = slot.wrapping_add(4);
        left -= 1;
    }
}

// Typed from 00cb9fd0
pub fn frees_the_buffer_of_a_cinfo_array(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CINFO_ARRAY);
    free_static_array_buffer(e, this.addr(), CINFO_ARRAY_FREE_SLOT);
}

// Typed from 00cba000
pub fn frees_the_buffer_of_a_type_array(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TYPE_ARRAY);
    free_static_array_buffer(e, this.addr(), TYPE_ARRAY_FREE_SLOT);
}

// Typed from 00cba0d0
pub fn releases_the_non_null_pointers(e: &mut Engine, _this: Ptr, pointers: u32, count: u32) {
    let mut index = 0;
    while index < count {
        let object = e.mem.u32(pointers.wrapping_add(4 * index));
        if object != 0 {
            release(e, object);
        }
        index += 1;
    }
}

// Typed from 00cba110
pub fn constructs_a_template_data(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.call(OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(me, VTABLE_TEMPLATE_DATA);
    let default_handle: u32 = e.global(FIXED_STRING_DEFAULT);
    e.mem.set_u32(me + 8, default_handle);
    e.mem.set_u32(me + 0xc, VTABLE_CINFO_ARRAY);
    for offset in [0x10u32, 0x14, 0x18] {
        e.mem.set_u32(me + offset, 0);
    }
    e.mem.set_u32(me + 0x1c, VTABLE_TYPE_ARRAY);
    for offset in [0x20u32, 0x24, 0x28] {
        e.mem.set_u32(me + offset, 0);
    }
    let old = e.mem.u32(me + 8);
    if old != 0 {
        let fresh = e.call(FIXED_STRING_ASSIGN, &args![0u32]).u32();
        e.mem.set_u32(me + 8, fresh);
        if old != e.global::<u32>(FIXED_STRING_DEFAULT) {
            e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
        }
    }
    this
}

// Typed from 00cba1d0
pub fn destroys_a_template_data(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_TEMPLATE_DATA);
    let size = e.mem.u32(me + 0x14);
    if size != 0 {
        let mut index = 0;
        loop {
            let cinfo = e.mem.u32(e.mem.u32(me + 0x10) + 4 * index);
            if cinfo != 0 {
                e.vcall(cinfo, 0, &args![1u32]);
            }
            index += 1;
            if index >= e.mem.u32(me + 0x14) {
                break;
            }
        }
    }
    let cinfos = me + 0xc;
    let buffer = e.mem.u32(me + 0x10);
    if buffer != 0 {
        free_array_buffer(e, cinfos, buffer);
    }
    let types = me + 0x1c;
    e.mem.set_u32(types, VTABLE_TYPE_ARRAY);
    free_static_array_buffer(e, types, TYPE_ARRAY_FREE_SLOT);
    e.mem.set_u32(cinfos, VTABLE_CINFO_ARRAY);
    free_static_array_buffer(e, cinfos, CINFO_ARRAY_FREE_SLOT);
    let name = e.mem.u32(me + 8);
    if name != e.global::<u32>(FIXED_STRING_DEFAULT) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    e.call(OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00cbaf20
pub fn constructs_a_template(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.call(EXTRA_DATA_CONSTRUCT, &args![this]);
    e.mem.set_u32(me, VTABLE_TEMPLATE);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0xc, VTABLE_TEMPLATE_ARRAY);
    this
}
