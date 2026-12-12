use engine_core::prelude::*;
const AT_EXIT: u32 = 0x00ec_658f;
const CREATE_SPHERE: u32 = 0x00c5_6680;
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const DISPLAY_SCALE: u32 = 0x011b_15c8;
const HAVOK_RADIUS: u32 = 0x10;
const INTERN_STRING: u32 = 0x00a5_b690;
const NAME_CLEANUP: u32 = 0x00fd_e1d0;
const NAME_GUARD: u32 = 0x0126_8294;
const NAME_HANDLE: u32 = 0x0126_8290;
const NAME_TEXT: u32 = 0x010c_3f88;
const SET_NAME: u32 = 0x00a5_b950;
const VSLOT_NODE_ATTACH: u32 = 0xdc;
fn load_quiet(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}
// Typed from 00ca09e0
pub fn bhk_sphere_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    _unused_2: u32,
) {
    let mut havok = 0;
    if this.addr() != 0 {
        havok = e.mem.u32(this.addr() + 8);
    }
    let radius = if havok != 0 {
        load_quiet(e, havok + HAVOK_RADIUS)
    } else {
        load_quiet(e, DEFAULT_RADIUS)
    };
    let scale = load_quiet(e, DISPLAY_SCALE);
    let scaled = x87_quiet(crate::native::to_float(
        f64::from(radius) * f64::from(scale),
    ));
    let sphere = e
        .call(CREATE_SPHERE, &args![scaled.to_bits(), 10u32, 10u32, 0u32])
        .u32();
    if sphere == 0 {
        return;
    }
    let guard: u32 = e.global(NAME_GUARD);
    if guard & 1 == 0 {
        e.set_global(NAME_GUARD, guard | 1);
        let handle = e.call(INTERN_STRING, &args![NAME_TEXT]).u32();
        e.set_global(NAME_HANDLE, handle);
        e.call(AT_EXIT, &args![NAME_CLEANUP]);
    }
    e.call(SET_NAME, &args![sphere, NAME_HANDLE]);
    e.vcall(node.addr(), VSLOT_NODE_ATTACH, &args![sphere, 1u32]);
}
