use engine_core::prelude::*;
const CREATE_CAPSULE_GEOMETRY: u32 = 0x00da_16d0;
// Typed from 00d22d70
pub fn hk_display_capsule_build_geometry(e: &mut Engine, this: Ptr) {
    let capsule = this.addr();
    let radius = x87_quiet(e.mem.f32(capsule + 0x80));
    let count_88 = e.mem.u32(capsule + 0x88);
    let count_84 = e.mem.u32(capsule + 0x84);
    e.call(
        CREATE_CAPSULE_GEOMETRY,
        &args![
            capsule + 0x60,
            capsule + 0x70,
            radius.to_bits(),
            count_88,
            count_84,
            capsule + 0x10,
            capsule + 8
        ],
    );
}
