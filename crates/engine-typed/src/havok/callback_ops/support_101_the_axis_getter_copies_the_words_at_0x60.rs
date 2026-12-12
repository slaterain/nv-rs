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
// Typed from 00de48a0
pub fn the_axis_getter_copies_the_words_at_0x60(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_vector_out(e, this.addr().wrapping_add(0x60), out.addr())
}

// Typed from 00de48c0
pub fn the_direction_getter_copies_the_words_at_0x70(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_vector_out(e, this.addr().wrapping_add(0x70), out.addr())
}

// Typed from 00de48e0
pub fn the_start_angle_getter_loads_the_float_at_0x90(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x90)))
}

// Typed from 00de48f0
pub fn the_end_angle_getter_loads_the_float_at_0x94(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x94)))
}

// Typed from 00de4900
pub fn the_radius_getter_loads_the_float_at_0x98(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x98)))
}

// Typed from 00de4920
pub fn the_centre_getter_copies_the_words_at_0x80(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_vector_out(e, this.addr().wrapping_add(0x80), out.addr())
}
