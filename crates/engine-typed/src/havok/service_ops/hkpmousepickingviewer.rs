use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SECOND_VTABLE: u32 = 0x010d_1cc4;
const THIRD_VTABLE: u32 = 0x010d_1cb4;
const VIEWER_VTABLE: u32 = 0x010d_1ce4;
// Typed from 00d66cb0
pub fn the_inner_release_callback_releases_only_for_its_own_world(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    if world == e.mem.u32(this.addr() + 8) {
        typed_call!(FAMILY,0x00d6_6c10, crate::havok::dispatch_ops::hkpmousepickingviewer::hkp_mouse_picking_viewer_release_object(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20))));
    }
}

// Typed from 00d66cd0
pub fn the_destructor_sets_the_vtables_and_jumps_to_the_base(e: &mut Engine, this: Ptr) {
    let viewer = this.addr();
    e.mem.set_u32(viewer, VIEWER_VTABLE);
    e.mem.set_u32(viewer + 8, SECOND_VTABLE);
    e.mem.set_u32(viewer + 0x20, THIRD_VTABLE);
    typed_call!(
        FAMILY,
        0x00d6_6c10,
        crate::havok::dispatch_ops::hkpmousepickingviewer::hkp_mouse_picking_viewer_release_object(
            e, this
        )
    );
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e, this
        )
    );
}

// Typed from 00d66e10
pub fn hkp_mouse_picking_viewer_consume_command(e: &mut Engine, this: Ptr, command: u8) {
    let interface = this.addr();
    let viewer = interface.wrapping_sub(8);
    match command {
        0xb0 => {
            e.with_stack(0x30, |e, frame| {
                // Frame: `+0xD` / `+0xE` / `+0xF` the status and result bytes, `+0x10` the pair,
                // `+0x20` the vector.
                let f = frame.addr();
                let stream = e.mem.u32(interface + 8);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, Ptr::new(stream), Ptr::new(f + 0x20)));
                let stream = e.mem.u32(interface + 8);
                typed_call!(FAMILY,0x00dd_8fe0, crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(e, Ptr::new(stream), f + 0x10, 8u32, 1u32 as i32));
                let stream = e.mem.u32(interface + 8);
                let ok = typed_call!(FAMILY,0x00dd_90e0, crate::havok::record_ops::hkiarchive::hk_i_archive_is_ok(e, Ptr::new(stream), Ptr::new(f + 0xe))).addr();
                if e.mem.u8(ok) != 0 {
                    let first = e.mem.u32(f + 0x10);
                    let second = e.mem.u32(f + 0x14);
                    typed_call!(FAMILY,0x00d6_6d00, crate::havok::dispatch_ops::hkpmousepickingviewer::hkp_mouse_picking_viewer_pick_object(e, Ptr::new(viewer), Ptr::<()>::new(f + 0xf), first, second, Ptr::<()>::new(f + 0x20)))
                    .cast::<()>();
                }
            });
        }
        0xb1 => {
            e.with_stack(0x30, |e, frame| {
                let f = frame.addr();
                let stream = e.mem.u32(interface + 8);
                typed_call!(FAMILY,0x00dd_ac60, crate::havok::dispatch_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_quad_vector4(e, Ptr::new(stream), Ptr::new(f + 0x10)));
                let stream = e.mem.u32(interface + 8);
                let ok = typed_call!(FAMILY,0x00dd_90e0, crate::havok::record_ops::hkiarchive::hk_i_archive_is_ok(e, Ptr::new(stream), Ptr::new(f + 0xd))).addr();
                if e.mem.u8(ok) != 0 {
                    e.call(0x00d6_6bf0, &args![viewer, f + 0x10]);
                }
            });
        }
        0xb2 => {
            typed_call!(FAMILY,0x00d6_6c10, crate::havok::dispatch_ops::hkpmousepickingviewer::hkp_mouse_picking_viewer_release_object(e, Ptr::new(viewer)));
        }
        _ => {}
    }
}
