use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LIST_VTABLE: u32 = 0x010c_93e4;
// Typed from 00cc0b50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn write_tag_file(
    e: &mut Engine,
    out: Ptr,
    object: u32,
    class: u32,
    tag: u32,
    flag: u8,
    _unused: u32,
    writer: u32,
) -> Ptr {
    e.with_stack(0x14, |e, local| {
        let local = local.addr();
        e.mem.set_u16(local + 6, 1);
        e.mem.set_u32(local, LIST_VTABLE);
        e.mem.set_u32(local + 8, 0);
        e.mem.set_u32(local + 0xc, 0);
        e.mem.set_u32(local + 0x10, 0x8000_0000);
        let writer = if writer == 0 { local } else { writer };
        let status = typed_call!(FAMILY,0x00d4_85a0, crate::havok::service_ops::hkserializeutil::hk_serialize_util_save_tagfile(e, object, class, tag, u32::from(flag != 0), writer));
        e.mem.set_u8(out.addr(), u8::from(status == 0));
        typed_call!(FAMILY,0x00cc_0ae0, crate::havok::geometry_ops::hkphavoksnapshot::the_list_destructor_destroys_its_items_and_frees_an_owned_block(e, Ptr::new(local)));
        out
    })
}

// Typed from 00cc0d60
pub fn hkp_havok_snapshot_save(
    e: &mut Engine,
    out: Ptr,
    source: u32,
    tag: u32,
    flag: u32,
    last: u32,
    extra: u32,
) -> Ptr {
    if source == 0 || tag == 0 {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    e.with_stack(0x1c, |e, frame| {
        let data = frame.addr();
        let slot = data + 0x18;
        e.mem.set_u32(slot, source);
        typed_call!(FAMILY,0x00d4_c220, crate::havok::scene_ops::hkpphysicsdata::the_constructor_makes_an_empty_data_object(e, Ptr::new(data)));
        typed_call!(FAMILY,0x00d4_c2d0, crate::havok::scene_ops::hkpphysicsdata::populate_makes_the_cinfo_and_the_contact_system_and_appends_it(e, Ptr::new(data), source, extra.to_le_bytes()[0]));
        let status = typed_call!(FAMILY,0x00cc_0d30, crate::havok::variant_ops::hkphavoksnapshot::save_physics_data_snapshot(e, Ptr::new(slot), data, tag, flag, last));

        let status = e.mem.u8(status.addr());
        typed_call!(FAMILY,0x00d4_c250, crate::havok::scene_ops::hkpphysicsdata::hkp_physics_data_destruct(e, Ptr::new(data)));
        e.mem.set_u8(out.addr(), status);
    });
    out
}
