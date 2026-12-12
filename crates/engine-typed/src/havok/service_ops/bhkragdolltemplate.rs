use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_BALL_AND_SOCKET: u32 = 0x0126_8648;
const VTABLE_BALL_AND_SOCKET: u32 = 0x010c_8b0c;
fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn destruct_template_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, VTABLE_TEMPLATE_ARRAY);
    let buffer = e.mem.u32(array + ARRAY_BUFFER);
    if buffer != 0 {
        let size = e.mem.u32(array + ARRAY_SIZE);
        typed_call!(
            FAMILY,
            0x00cb_a0d0,
            crate::havok::dispatch_ops::bhkragdolltemplate::releases_the_non_null_pointers(
                e,
                Ptr::new(array),
                buffer,
                size
            )
        );
        let buffer = e.mem.u32(array + ARRAY_BUFFER);
        free_array_buffer(e, array, buffer);
    }
}
const ARRAY_BUFFER: u32 = 4;
const ARRAY_SIZE: u32 = 8;
const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;
fn free_array_buffer(e: &mut Engine, array: u32, buffer: u32) {
    e.vcall(array, 8, &args![buffer]);
    e.mem.set_u32(array + ARRAY_BUFFER, 0);
    e.mem.set_u32(array + 0xc, 0);
    e.mem.set_u32(array + ARRAY_SIZE, 0);
}
const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;
const ARRAY_RESERVED: u32 = 0xc;
const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;
const VTABLE_TEMPLATE: u32 = 0x010c_8dcc;
const EXTRA_DATA_SET_NAME: u32 = 0x00a5_b950;
const RAGDOLL_TEMPLATE_NAME: u32 = 0x011f_49e0;
// Typed from 00cb9b30
pub fn builds_a_ball_and_socket_constraint_from_the_holder(
    e: &mut Engine,
    this: Ptr,
    holder: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_99a0,
        crate::havok::dispatch_ops::bhkragdolltemplate::builds_a_constraint_from_the_holder(
            e, this, holder
        )
    )
    .cast::<()>();
    e.mem.set_u32(this.addr(), VTABLE_BALL_AND_SOCKET);
    count_up(e, COUNT_BALL_AND_SOCKET);
    this
}

// Typed from 00cba030
pub fn bhk_cinfo_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_9fd0,
        crate::havok::dispatch_ops::bhkragdolltemplate::frees_the_buffer_of_a_cinfo_array(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cba080
pub fn bhk_type_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_a000,
        crate::havok::dispatch_ops::bhkragdolltemplate::frees_the_buffer_of_a_type_array(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cba2d0
pub fn allocates_and_constructs_a_template_data(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x40u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00cb_a110,
        crate::havok::dispatch_ops::bhkragdolltemplate::constructs_a_template_data(
            e,
            Ptr::new(block)
        )
    )
    .cast::<()>()
}

// Typed from 00cbadb0
pub fn releases_the_items_and_frees_the_buffer(e: &mut Engine, this: Ptr) {
    destruct_template_array(e, this.addr());
}

// Typed from 00cbadf0
pub fn with_a_count_of_zero_releases_the_items_and_maybe_frees_the_buffer(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    shrink: u32,
) {
    let me = this.addr();
    if count == 0 {
        let buffer = e.mem.u32(me + ARRAY_BUFFER);
        if buffer == 0 {
            return;
        }
        let size = e.mem.u32(me + ARRAY_SIZE);
        typed_call!(
            FAMILY,
            0x00cb_a0d0,
            crate::havok::dispatch_ops::bhkragdolltemplate::releases_the_non_null_pointers(
                e, this, buffer, size
            )
        );
        if shrink.to_le_bytes()[0] != 0 {
            let buffer = e.mem.u32(me + ARRAY_BUFFER);
            e.vcall(me, 8, &args![buffer]);
            e.mem.set_u32(me + ARRAY_BUFFER, 0);
            e.mem.set_u32(me + ARRAY_RESERVED, 0);
        }
        e.mem.set_u32(me + ARRAY_SIZE, 0);
        return;
    }
    let reserved = e.mem.u32(me + ARRAY_RESERVED);
    if count > reserved {
        if reserved == 0 {
            let buffer = e.vcall(me, 4, &args![count]).u32();
            e.mem.set_u32(me + ARRAY_BUFFER, buffer);
        } else {
            let size = e.mem.u32(me + ARRAY_SIZE);
            e.call(ARRAY_REALLOCATE, &args![this, count, size]);
        }
        e.mem.set_u32(me + ARRAY_RESERVED, count);
    } else {
        let size = e.mem.u32(me + ARRAY_SIZE);
        if count < size {
            let buffer = e.mem.u32(me + ARRAY_BUFFER);
            typed_call!(
                FAMILY,
                0x00cb_a0d0,
                crate::havok::dispatch_ops::bhkragdolltemplate::releases_the_non_null_pointers(
                    e,
                    this,
                    buffer.wrapping_add(4 * count),
                    size - count
                )
            );
            e.mem.set_u32(me + ARRAY_SIZE, count);
            if shrink.to_le_bytes()[0] != 0 && count <= e.mem.u32(me + ARRAY_RESERVED) >> 2 {
                e.call(ARRAY_REALLOCATE, &args![this, count, count]);
                e.mem.set_u32(me + ARRAY_RESERVED, count);
            }
            return;
        }
    }
    let size = e.mem.u32(me + ARRAY_SIZE);
    let buffer = e.mem.u32(me + ARRAY_BUFFER);
    typed_call!(
        FAMILY,
        0x00cb_9d50,
        crate::havok::dispatch_ops::bhkragdolltemplate::clears_the_pointer_slots(
            e,
            this,
            buffer.wrapping_add(size.wrapping_mul(4)),
            count.wrapping_sub(size)
        )
    );
    e.mem.set_u32(me + ARRAY_SIZE, count);
}

// Typed from 00cbaec0
pub fn bhk_template_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_template_array(e, this.addr());
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cbaf90
pub fn destroys_a_template(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_TEMPLATE);
    let array = me + 0xc;
    let buffer = e.mem.u32(me + 0x10);
    if buffer != 0 {
        let size = e.mem.u32(array + ARRAY_SIZE);
        typed_call!(
            FAMILY,
            0x00cb_a0d0,
            crate::havok::dispatch_ops::bhkragdolltemplate::releases_the_non_null_pointers(
                e,
                Ptr::new(array),
                buffer,
                size
            )
        );
        let buffer = e.mem.u32(array + ARRAY_BUFFER);
        free_array_buffer(e, array, buffer);
    }
    destruct_template_array(e, array);
    e.call(EXTRA_DATA_DESTRUCT, &args![this]);
}

// Typed from 00cbb0c0
pub fn allocates_constructs_and_names_a_template(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x1cu32]).u32();
    let mut object = Ptr::NULL;
    if block != 0 {
        object = typed_call!(
            FAMILY,
            0x00cb_af20,
            crate::havok::dispatch_ops::bhkragdolltemplate::constructs_a_template(
                e,
                Ptr::new(block)
            )
        )
        .cast::<()>();
    }
    e.call(EXTRA_DATA_SET_NAME, &args![object, RAGDOLL_TEMPLATE_NAME]);
    object
}
