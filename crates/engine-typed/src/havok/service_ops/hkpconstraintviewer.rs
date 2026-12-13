use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DRAWER_SCALE: u32 = 0x011b_6168;
const LABEL_DRAW: u32 = 0x010d_2160;
const LABEL_END: u32 = 0x010c_41f8;
const PROCESS_ID: u32 = 0x0126_901c;
fn drawing_for(kind: u32) -> Option<(Flavour, u32)> {
    Some(match kind {
        0 => (Flavour::Plain, 0x00de_8090),
        1 => (Flavour::Plain, 0x00de_7f20),
        2 => (Flavour::OneGeometry, 0x00de_7a70),
        3 => (Flavour::Plain, 0x00de_7020),
        6 => (Flavour::Plain, 0x00de_7730),
        7 => (Flavour::Ragdoll, 0x00de_6730),
        8 => (Flavour::Plain, 0x00de_7580),
        9 => (Flavour::Plain, 0x00de_71d0),
        14 => (Flavour::Plain, 0x00de_6d80),
        15 => (Flavour::Plain, 0x00de_6550),
        18 => (Flavour::OneGeometry, 0x00de_5fe0),
        19 => (Flavour::Ragdoll, 0x00de_59f0),
        100..=102 => (Flavour::Plain, 0x00de_6390),
        _ => return None,
    })
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d69260
pub fn draw(e: &mut Engine, this: Ptr, constraint: Ptr, entity: Ptr, display: u32) {
    visit_draw(e, this, constraint, entity, display)
}

#[allow(clippy::only_used_in_recursion)] // Forward the viewer unchanged to each child.
fn visit_draw(e: &mut Engine, this: Ptr, constraint: Ptr, entity: Ptr, display: u32) {
    profile_record(e, LABEL_DRAW);
    let at = constraint.addr();
    let data = e.mem.u32(at + 0xc);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    typed_call!(FAMILY,0x00c9_0490, crate::havok::dispatch_ops::hkreferencedobject::lock_enter_takes_the_critical_section_once_and_recurses(e));
    e.with_stack(0x600, |e, frame| {
        let base = frame.addr();
        let drawer = base + 0x54;
        let ragdoll = base + 0x1c4;
        let instance = base + 0x1c;
        let outline = entity.addr().wrapping_add(0x10);
        match kind {
            12 => {
                let data = e.mem.u32(at + 0xc);
                let wrapped = e.mem.u32(data + 0x18);
                let first = e.mem.u32(at + 0x14);
                let second = e.mem.u32(at + 0x18);
                typed_call!(FAMILY,0x00cf_3ea0, crate::havok::dispatch_ops::hkpconstraintinstance::construct_instance(e, Ptr::new(instance), first, second, wrapped, 1u8));
                visit_draw(e, this, Ptr::new(instance), entity, display);
                typed_call!(FAMILY,0x00cf_40b0, crate::havok::dispatch_ops::hkpconstraintinstance::destruct_instance(e, Ptr::new(instance)));
            }
            13 => {
                let data = e.mem.u32(at + 0xc);
                let second = e.mem.u32(at + 0x18);
                let first = e.mem.u32(at + 0x14);
                let wrapped = typed_call!(FAMILY,0x00cd_f6c0, crate::havok::scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(e, Ptr::new(data))).addr();
                typed_call!(FAMILY,0x00cf_3ea0, crate::havok::dispatch_ops::hkpconstraintinstance::construct_instance(e, Ptr::new(instance), first, second, wrapped, 1u8));
                visit_draw(e, this, Ptr::new(instance), entity, display);
                typed_call!(FAMILY,0x00cf_40b0, crate::havok::dispatch_ops::hkpconstraintinstance::destruct_instance(e, Ptr::new(instance)));
            }
            _ => {
                if let Some((flavour, draw_address)) = drawing_for(kind) {
                    let object = match flavour {
                        Flavour::Plain => {
                            typed_call!(FAMILY,0x00de_4470, crate::havok::sdk::support_101_a_signalling_constant_is_stored_quiet::a_signalling_constant_is_stored_quiet(e, Ptr::new(drawer)));
                            drawer
                        }
                        Flavour::OneGeometry => {
                            typed_call!(FAMILY,0x00d6_9a20, crate::havok::dispatch_ops::hkpconstraintviewer::construct_one_geometry_drawer(e, Ptr::new(drawer))).cast::<()>();
                            drawer
                        }
                        Flavour::Ragdoll => {
                            typed_call!(FAMILY,0x00d6_9a40, crate::havok::dispatch_ops::hkpconstraintviewer::construct_ragdoll_drawer(e, Ptr::new(ragdoll))).cast::<()>();
                            ragdoll
                        }
                    };
                    let scale = x87_quiet_bits(e.mem.u32(DRAWER_SCALE));
                    typed_call!(FAMILY,0x00de_47d0, crate::havok::sdk::hkpconstraintdrawer::set_scale(e, Ptr::new(object), scale));
                    let process: u32 = e.global(PROCESS_ID);
                    e.call(
                        draw_address,
                        &args![object, constraint, display, outline, process],
                    );
                    match flavour {
                        Flavour::Plain => {}
                        Flavour::OneGeometry => {
                            typed_call!(FAMILY,0x00da_2560, crate::havok::dispatch_ops::hkdisplaygeometry::hk_display_geometry_destructor(e, Ptr::new(drawer + 0xd0)));
                        }
                        Flavour::Ragdoll => {
                            typed_call!(FAMILY,0x00d6_9a80, crate::havok::dispatch_ops::hkpconstraintviewer::destruct_ragdoll_drawer(e, Ptr::new(ragdoll)));
                        }
                    }
                }
            }
        }
    });
    typed_call!(
        FAMILY,
        0x00c9_04e0,
        crate::havok::dispatch_ops::hkreferencedobject::lock_leave_releases_at_depth_zero(e)
    );
    profile_record(e, LABEL_END);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Flavour {
    /// The plain drawer (`00de4470`).
    Plain,
    /// The drawer with one geometry holder (`00d69a20`).
    OneGeometry,
    /// The ragdoll drawer with four geometry holders (`00d69a40`).
    Ragdoll,
}
