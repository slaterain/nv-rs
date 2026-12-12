use engine_core::prelude::*;
fn copy_vector_out(e: &mut Engine, from: u32, out: u32) -> Ptr {
    let first = e.mem.u32(from);
    e.mem.set_u32(out, first);
    let second = e.mem.u32(from.wrapping_add(4));
    e.mem.set_u32(out.wrapping_add(4), second);
    let third = e.mem.u32(from.wrapping_add(8));
    let fourth = e.mem.u32(from.wrapping_add(0xc));
    e.mem.set_u32(out.wrapping_add(8), third);
    e.mem.set_u32(out.wrapping_add(0xc), fourth);
    Ptr::new(out)
}
// Typed from 00de5300
pub fn the_point_getter_copies_the_words_at_0x60(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_vector_out(e, this.addr().wrapping_add(0x60), out.addr())
}

// Typed from 00de5320
pub fn the_direction_getter_copies_the_words_at_0x70(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_vector_out(e, this.addr().wrapping_add(0x70), out.addr())
}

// Typed from 00de5340
pub fn the_scale_getter_loads_the_float_at_0x88(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x88)))
}

// Typed from 00de5350
pub fn the_angle_getter_loads_the_float_at_0x84(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x84)))
}
