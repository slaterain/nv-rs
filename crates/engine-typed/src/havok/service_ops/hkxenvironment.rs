use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const STRING_PTR_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00e3f3b0
pub fn hkx_environment_set_variable(e: &mut Engine, this: Ptr, name: u32, value: u32) -> u32 {
    let base = this.addr();
    let index = typed_call!(
        FAMILY,
        0x00e3_f230,
        crate::havok::dispatch_ops::hkxenvironment::hkx_environment_find_variable_by_name(
            e, this, name
        )
    );
    if value == 0 {
        if index == -1 {
            return 1;
        }
        let entry = e
            .mem
            .u32(base + 8)
            .wrapping_add((index as u32).wrapping_mul(8));
        e.call(STRING_PTR_DESTRUCT, &args![entry.wrapping_add(4)]);
        e.call(STRING_PTR_DESTRUCT, &args![entry]);
        let count = e.mem.u32(base + 0xc).wrapping_sub(1);
        e.mem.set_u32(base + 0xc, count);
        if count as i32 != index {
            let data = e.mem.u32(base + 8);
            let last = data.wrapping_add(count.wrapping_mul(8));
            let target = data.wrapping_add((index as u32).wrapping_mul(8));
            for word in 0..2 {
                let moved = e.mem.u32(last + 4 * word);
                e.mem.set_u32(target + 4 * word, moved);
            }
        }
        return 0;
    }
    if index != -1 {
        let entry = e
            .mem
            .u32(base + 8)
            .wrapping_add((index as u32).wrapping_mul(8));
        e.call(STRING_PTR_ASSIGN_TEXT, &args![entry.wrapping_add(4), value]);
        return 0;
    }
    e.with_stack(8, |e, temporaries| {
        let name_temporary = temporaries.addr();
        let value_temporary = temporaries.addr() + 4;
        e.call(STRING_PTR_CONSTRUCT, &args![name_temporary]);
        e.call(STRING_PTR_CONSTRUCT, &args![value_temporary]);
        e.call(STRING_PTR_ASSIGN_TEXT, &args![name_temporary, name]);
        e.call(STRING_PTR_ASSIGN_TEXT, &args![value_temporary, value]);
        let array = base + 8;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if e.mem.u32(array + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    8u32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
        if entry != 0 {
            e.call(STRING_PTR_COPY_CONSTRUCT, &args![entry, name_temporary]);
            e.call(
                STRING_PTR_COPY_CONSTRUCT,
                &args![entry.wrapping_add(4), value_temporary],
            );
        }
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        e.call(STRING_PTR_DESTRUCT, &args![value_temporary]);
        e.call(STRING_PTR_DESTRUCT, &args![name_temporary]);
    });
    0
}
