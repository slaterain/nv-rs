use engine_core::prelude::*;
fn fistp(value: f32) -> i32 {
    let wide = f64::from(value);
    let mut rounded = wide.round();
    if (wide - wide.trunc()).abs() == 0.5 && rounded % 2.0 != 0.0 {
        rounded -= wide.signum();
    }
    if rounded.is_nan() || rounded < f64::from(i32::MIN) || rounded > f64::from(i32::MAX) {
        i32::MIN
    } else {
        engine_core::x87::fistp_chop(rounded)
    }
}
fn short(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u16(at) as i16)
}
fn vec4(e: &Engine, at: u32) -> [f32; 4] {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
// Typed from 00e645b0
pub fn generate(
    e: &mut Engine,
    this: Ptr,
    half_extents: Ptr,
    transform: Ptr,
    radius: Ptr,
    query: Ptr,
) {
    let me = this.addr();
    let half = vec4(e, half_extents.addr());
    let m = transform.addr();
    let rows = [vec4(e, m), vec4(e, m + 0x10), vec4(e, m + 0x20)];
    let translation = vec4(e, m + 0x30);
    let radius_value = e.mem.f32(radius.addr());
    let mut extent = [0.0f32; 4];
    for i in 0..4 {
        let along_y = (half[1] * rows[1][i]).abs();
        let along_x = (half[0] * rows[0][i]).abs();
        let along_z = (half[2] * rows[2][i]).abs();
        extent[i] = ((along_y + along_x) + along_z) + radius_value;
    }
    let mut lower = [0.0f32; 4];
    let mut upper = [0.0f32; 4];
    for i in 0..4 {
        lower[i] = translation[i] + -extent[i];
        upper[i] = translation[i] + extent[i];
    }
    let object = e.mem.u32(me + 0x44);
    let scale = e.mem.f32(object + 0x1c);
    // One bound converted to the grid: `((value - origin) * scale)` through a single store,
    // then rounded.
    let grid = |e: &Engine, value: f32, axis: u32| -> i32 {
        let origin = e.mem.f32(object + 0x10 + 4 * axis);
        let scaled =
            crate::native::to_float((f64::from(value) - f64::from(origin)) * f64::from(scale));
        fistp(scaled)
    };
    let low_x = grid(e, lower[0], 0).wrapping_sub(1);
    e.mem
        .set_u32(me + 0x20, u32::from_ne_bytes(low_x.to_ne_bytes()));
    let high_x = grid(e, upper[0], 0).wrapping_add(1);
    e.mem
        .set_u32(me + 0x10, u32::from_ne_bytes(high_x.to_ne_bytes()));
    let low_y = grid(e, lower[1], 1).wrapping_sub(1);
    e.mem
        .set_u32(me + 0x24, u32::from_ne_bytes(low_y.to_ne_bytes()));
    let high_y = grid(e, upper[1], 1).wrapping_add(1);
    e.mem
        .set_u32(me + 0x14, u32::from_ne_bytes(high_y.to_ne_bytes()));
    let low_z = grid(e, lower[2], 2).wrapping_sub(1);
    e.mem
        .set_u32(me + 0x28, u32::from_ne_bytes(low_z.to_ne_bytes()));
    let high_z = grid(e, upper[2], 2).wrapping_add(1);
    e.mem.set_u32(
        me + 0x30,
        u32::from_ne_bytes((low_x.wrapping_add(high_x) >> 1).to_ne_bytes()),
    );
    e.mem.set_u32(
        me + 0x34,
        u32::from_ne_bytes((low_y.wrapping_add(high_y) >> 1).to_ne_bytes()),
    );
    e.mem
        .set_u32(me + 0x18, u32::from_ne_bytes(high_z.to_ne_bytes()));
    e.mem.set_u32(
        me + 0x38,
        u32::from_ne_bytes((low_z.wrapping_add(high_z) >> 1).to_ne_bytes()),
    );
    let squares = [half[0] * half[0], half[1] * half[1], half[2] * half[2]];
    let length = ((squares[2]) + (squares[1] + squares[0])).sqrt();
    let reach = crate::native::to_float(f64::from(x87_quiet(radius_value)) + f64::from(length));
    let scaled = crate::native::to_float(f64::from(reach) * f64::from(scale));
    e.mem.set_u32(
        me + 0x3c,
        u32::from_ne_bytes(fistp(scaled).wrapping_add(1).to_ne_bytes()),
    );
    let out = query.addr();
    let words = [
        (4, short(e, me + 0x22)),
        (0, short(e, me + 0x12).wrapping_add(1)),
        (5, short(e, me + 0x26)),
        (1, short(e, me + 0x16).wrapping_add(1)),
        (6, short(e, me + 0x2a)),
        (2, short(e, me + 0x1a).wrapping_add(1)),
        (8, short(e, me + 0x32)),
        (9, short(e, me + 0x36)),
        (10, short(e, me + 0x3a)),
        (11, short(e, me + 0x3e).wrapping_add(1)),
    ];
    for (index, value) in words {
        e.mem
            .set_u32(out + 4 * index, u32::from_ne_bytes(value.to_ne_bytes()));
    }
    for index in 12..18 {
        e.mem.set_u32(out + 4 * index, 0);
    }
}
