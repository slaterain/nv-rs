use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FORMAT: u32 = 0x0040_6d00;
const FORMAT_POSITION: u32 = 0x010c_88f8;
const FORMAT_RADIUS: u32 = 0x010c_88ec;
const MULTI_SPHERE_RTTI: u32 = 0x0126_83e0;
const NAME_NUM_SPHERES: u32 = 0x010c_8900;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const POSITION_SCALE: u32 = 0x011b_1cd4;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00cb7d80
pub fn bhk_multi_sphere_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00ca_05b0,
        crate::havok::object_ops::bhksphererepshape::bhk_sphere_rep_shape_get_viewer_strings(
            e,
            this,
            Ptr::new(strings)
        )
    );
    let class_name = e.global::<u32>(MULTI_SPHERE_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let havok = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let count = if havok != 0 {
        e.mem.u32(havok + 0x10) as i32
    } else {
        0
    };
    let text = e
        .call(VIEWER_STRING_INT, &args![NAME_NUM_SPHERES, count as u32])
        .u32();
    push_viewer_string(e, strings, text);
    if havok != 0 && havok.wrapping_add(0x20) != 0 {
        let scale = f64::from(e.global::<f32>(POSITION_SCALE));
        let mut sphere = havok + 0x20;
        let mut index = 0i32;
        while index < count {
            let x = f64::from(e.mem.f32(sphere));
            let y = f64::from(e.mem.f32(sphere + 4));
            let z = f64::from(e.mem.f32(sphere + 8));
            let radius = x87_quiet_bits(e.mem.u32(sphere + 0xc));
            let point = [
                crate::native::to_float(x * scale),
                crate::native::to_float(y * scale),
                crate::native::to_float(z * scale),
            ];
            let name = e.with_stack(0x20, |e, buffer| {
                e.call(
                    FORMAT,
                    &args![buffer, 0x20u32, FORMAT_POSITION, index as u32],
                );
                e.with_stack(12, |e, local| {
                    for (lane, value) in point.into_iter().enumerate() {
                        e.mem.set_f32(
                            local.addr()
                                + 4 * u32::try_from(lane).expect("index fits in a game word"),
                            value,
                        );
                    }
                    e.call(POINT_GET_VIEWER_STRING, &args![local, buffer]).u32()
                })
            });
            push_viewer_string(e, strings, name);
            let text = e.with_stack(0x20, |e, buffer| {
                e.call(FORMAT, &args![buffer, 0x20u32, FORMAT_RADIUS, index as u32]);
                e.call(VIEWER_STRING_FLOAT, &args![buffer, radius]).u32()
            });
            push_viewer_string(e, strings, text);
            sphere = sphere.wrapping_add(0x10);
            index += 1;
        }
    }
    e.mem.set_u32(word, saved);
}
