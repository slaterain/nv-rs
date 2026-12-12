use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dcb1c0
pub fn struct_array_implementation_set_object(e: &mut Engine, this: u32, index: i32, object: u32) {
    e.with_stack(8, |e, value| {
        let mut record_index = 0i32;
        while record_index < e.mem.i32(this + 0x10) {
            let record = e
                .mem
                .u32(this + 0xc)
                .wrapping_add((record_index as u32).wrapping_mul(8));
            let name = e.mem.u32(record);
            let answer = e.vcall(object, 0xc, &args![value.addr(), name]).u32();
            let value_first = e.mem.u32(answer);
            let value_second = e.mem.u32(answer + 4);
            let array = e.mem.u32(record + 4);
            typed_call!(
                FAMILY,
                0x00dc_af70,
                crate::havok::dispatch_ops::hkdataobjectdict::hk_data_array_impl_set(
                    e,
                    array,
                    index,
                    value_first,
                    value_second
                )
            );
            record_index += 1;
        }
    });
}
