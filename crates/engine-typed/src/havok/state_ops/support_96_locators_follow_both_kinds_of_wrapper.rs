use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
enum Kind {
    /// Types 0, 8 and 15.
    Translation,
    /// Types 1, 2, 6, 7, 9 and 14.
    Rotation,
    /// Type 12: the wrapped data is the pointer at `+0x18`.
    Wrapper,
    /// Type 13: the wrapped data is what `00cdf6d0`/`00cdf6c0` (the word at `+0xc`) answers.
    Malleable,
    /// Types 3, 4, 5, 10, 11 and everything above 15.
    Nothing,
}
fn locate_part(
    e: &mut Engine,
    mut data: u32,
    translation_offset: u32,
    rotation_offset: u32,
) -> u32 {
    let mut ty = constraint_type(e, data);
    loop {
        match kind(ty) {
            Kind::Translation => return data.wrapping_add(translation_offset),
            Kind::Rotation => return data.wrapping_add(rotation_offset),
            Kind::Nothing => return DEFAULT_PIVOT,
            Kind::Wrapper => data = e.mem.u32(data.wrapping_add(0x18)),
            Kind::Malleable => {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6d0,
                    crate::havok::scalar::constraint_child(e, Ptr::new(data))
                )
                .addr()
            }
        }
        ty = constraint_type(e, data);
    }
}
const DEFAULT_PIVOT: u32 = 0x0126_7e30;
fn constraint_type(e: &mut Engine, data: u32) -> u32 {
    e.vcall(data, 0x20, &args![]).u32()
}
fn kind(constraint_type: u32) -> Kind {
    match constraint_type {
        0 | 8 | 15 => Kind::Translation,
        1 | 2 | 6 | 7 | 9 | 14 => Kind::Rotation,
        12 => Kind::Wrapper,
        13 => Kind::Malleable,
        _ => Kind::Nothing,
    }
}
// Typed from 00d84d30
pub fn locators_follow_both_kinds_of_wrapper(e: &mut Engine, data: u32) -> u32 {
    locate_part(e, data, 0x30, 0x90)
}
