use super::layouts::ForwardingPackfileListerer;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn forward_data_object_in_frame(
    e: &mut Engine,
    this: Ptr<ForwardingPackfileListerer>,
    out: u32,
    input: u32,
    forwarded: u32,
    frame: u32,
) -> bool {
    {
        let class_slot = frame + 0x28;
        typed_call!(
            FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(
                e,
                Ptr::new(input),
                Ptr::new(class_slot)
            )
        );
        let singleton = e.mem.u32(REGISTRIES_SINGLETON);
        let registry = e.vcall(singleton, 0x10, &args![]).u32();
        let lookup_slot = e.mem.u32(registry) + 0x10;
        let name = typed_call!(
            FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_slot))
        );
        let lookup = e.mem.u32(lookup_slot);
        let mut class = e.call(lookup, &args![registry, name]).u32();

        let pair = frame + 0x10;
        typed_call!(
            FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                Ptr::new(input),
                Ptr::new(pair + 8)
            )
        );
        let handle_class = e.mem.u32(pair + 0xc);
        let handle_object = e.mem.u32(pair + 8);
        e.mem.set_u32(pair, handle_object);
        if handle_class != 0 {
            class = handle_class;
        }
        e.mem.set_u32(pair + 4, class);
        e.vcall(forwarded, 0xc, &args![pair, pair + 4]);
        let object_cell = e.mem.u32(pair);
        let class_cell = e.mem.u32(pair + 4);
        let changed = object_cell != e.mem.u32(pair + 8) || class_cell != class;
        if changed {
            typed_call!(FAMILY,0x00d4_93e0, crate::havok::dispatch_ops::hkserializeutil::forwarding_packfile_listerer_wrap_object(e, this.cast(), out, object_cell, class_cell));
            typed_call!(
                FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_slot))
            );
            return true;
        }
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_slot))
        );
    }
    false
}
const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;
// Typed from 00d49420
pub fn forwarding_packfile_listerer_add_data_object_callback(
    e: &mut Engine,
    this: Ptr<ForwardingPackfileListerer>,
    out: u32,
    input: u32,
) -> u32 {
    let forwarded = e
        .get(this, ForwardingPackfileListerer::forwarded_listener)
        .addr();
    if forwarded != 0
        && !typed_call!(
            FAMILY,
            0x00db_a980,
            crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(input))
        )
    {
        // The exe's frame (`SUB ESP,0x10`, four pushes) taken with the arguments: the pair at
        // +0x10 (00d4948c / 00d49478), the return address at +0x20; the class goes into the
        // `input` argument's own slot, +0x28 (00d49446; `input` itself is kept in `EBX`).
        let replaced = e.with_stack(0x2c, |e, frame| {
            let frame = frame.addr();
            e.mem.set_u32(frame + 0x24, out);
            e.mem.set_u32(frame + 0x28, input);
            forward_data_object_in_frame(e, this, out, input, forwarded, frame)
        });
        if replaced {
            return out;
        }
    }
    typed_call!(
        FAMILY,
        0x00db_a780,
        crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(
            e,
            Ptr::new(out),
            Ptr::new(input)
        )
    );
    out
}
