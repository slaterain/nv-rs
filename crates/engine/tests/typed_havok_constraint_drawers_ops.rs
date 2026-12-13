//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::havok::constraint_drawers_ops;
fn scene(e: &mut Engine) -> Vec<u32> {
    let set_block = |e: &mut Engine, p: u32, v: [f32; 4]| {
        for (i, value) in v.into_iter().enumerate() {
            e.mem.set_f32(p + 4 * i as u32, value);
        }
    };
    e.map(0x0100_0000, 0x0030_0000);
    e.mem.set_f32(0x0101_1d78, 0.0);
    e.mem.set_f32(0x0101_7718, 3.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_u32(0x010c_44d0, 0x8000_0000);
    e.mem.set_u32(0x010c_44d0 + 4, 0x8000_0000);
    e.mem.set_u32(0x010c_44d0 + 8, 0x8000_0000);
    e.mem.set_u32(0x010c_44d0 + 12, 0x8000_0000);
    e.mem
        .set_f64(0x0103_0f38, f64::from_bits(0x3ff9_21fb_6000_0000));
    e.mem.set_f64(0x0101_de30, 0.75);
    e.mem.set_f64(0x0109_7800, -0.75);
    e.mem.set_f64(0x0101_1588, 0.5);

    let drawer = e.mem.alloc(0x300);
    for (offset, value) in [
        (0x1c, 2.0f32),
        (0, 3.0),
        (0xc, 5.0),
        (0x10, 7.0),
        (0x14, 11.0),
        (4, 13.0),
    ] {
        e.mem.set_f32(drawer + offset, value);
    }
    e.mem.set_u32(drawer + 0x18, 24);
    set_block(e, drawer + 0x40, [10.0, 20.0, 30.0, 0.0]);
    set_block(e, drawer + 0x50, [1.0, 2.0, 3.0, 0.0]);
    let data = e.mem.alloc(0x100);
    set_block(e, data + 0x20, [0.0, 0.0, 1.0, 0.0]);
    set_block(e, data + 0x30, [1.0, 0.0, 0.0, 0.0]);
    set_block(e, data + 0x40, [0.0, 3.0, 4.0, 0.0]);
    set_block(e, data + 0x50, [1.0, 0.0, 0.0, 0.0]);
    set_block(e, data + 0x60, [0.0, 1.0, 0.0, 0.0]);
    set_block(e, data + 0x70, [0.0, 0.0, 1.0, 0.0]);
    e.mem.set_f32(data + 0x84, 0.25);
    e.mem.set_f32(data + 0x88, 0.75);
    e.mem.set_f32(data + 0xa0, 0.7);
    e.mem.set_f32(data + 0xb0, 0.4);
    e.mem.set_f32(data + 0xb4, -0.3);
    let constraint = e.mem.alloc(0x20);
    e.mem.set_u32(constraint + 0xc, data);
    let handler = e.mem.alloc(8);
    let vt = e.mem.alloc(0x60);
    e.mem.set_u32(handler, vt);
    e.mem.set_u32(vt + 0x24, 0x0200_0100);
    e.mem.set_u32(vt + 0x38, 0x0200_0120);
    let router = e.mem.alloc(32);
    e.register_double(0x00c8_5750, move |_, _| router.into_ret());
    e.register_double(0x00c9_08c0, |e, a| {
        let data = e.mem.alloc(a[2] * 4);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, a[2] | 0x8000_0000);
        Ret::default()
    });
    e.mem.set_f64(0x0101_1598, -0.5);
    e.mem.set_f32(0x0104_eab4, 1.0);
    for addr in [
        0x00e1_0a10,
        0x00de_47e0,
        0x00de_44c0,
        0x00de_4530,
        0x00c7_f640,
        0x00c7_f700,
        0x00e1_0d50,
        0x00ca_bb00,
        0x00ca_bb30,
        0x00de_5370,
        0x00de_4950,
        0x00de_4ee0,
        0x0200_0100,
        0x0200_0120,
        0x00ec_62c0,
    ] {
        e.register_double(addr, |_, _| Ret {
            eax: 2,
            ..Ret::default()
        });
    }
    args![drawer, constraint, handler, 3u32, 5u32].to_vec()
}
#[test]
fn draw_cone_plane() {
    Diff::new(entry!(
        0x00de_59f0,
        constraint_drawers_ops::display::draw_cone_plane(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_44c0,
        0x00c7_f700,
        0x00e1_0d50,
        0x00ca_bb00,
        0x00de_5370,
        0x00de_4ee0,
        0x00c8_5750,
        0x00c9_08c0,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_limit_fan() {
    Diff::new(entry!(
        0x00de_5fe0,
        constraint_drawers_ops::display::draw_limit_fan(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_4530,
        0x00de_44c0,
        0x00c7_f700,
        0x00ca_bb30,
        0x00de_4950,
        0x00c8_5750,
        0x00c9_08c0,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_row() {
    Diff::new(entry!(
        0x00de_6550,
        constraint_drawers_ops::display::draw_row(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_44c0,
        0x00de_4530,
        0x00c7_f700,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_packed_cone() {
    Diff::new(entry!(
        0x00de_6730,
        constraint_drawers_ops::display::draw_packed_cone(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_44c0,
        0x00c7_f700,
        0x00e1_0d50,
        0x00ca_bb00,
        0x00de_5370,
        0x00de_4ee0,
        0x00c8_5750,
        0x00c9_08c0,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_frame_limits() {
    Diff::new(entry!(
        0x00de_6d80,
        constraint_drawers_ops::display::draw_frame_limits(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_44c0,
        0x00de_4530,
        0x00c7_f700,
        0x00ca_bb30,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_axis_marks() {
    Diff::new(entry!(
        0x00de_71d0,
        constraint_drawers_ops::display::draw_axis_marks(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_4530,
        0x00de_44c0,
        0x00c7_f700,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_hinge() {
    Diff::new(entry!(
        0x00de_7730,
        constraint_drawers_ops::display::draw_hinge(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_44c0,
        0x00de_4530,
        0x00c7_f700,
        0x00ca_bb30,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_range() {
    Diff::new(entry!(
        0x00de_7a70,
        constraint_drawers_ops::display::draw_range(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_4530,
        0x00de_44c0,
        0x00c7_f700,
        0x00ca_bb30,
    ])
    .run()
    .assert_same();
}

#[test]
fn draw_hinge_axis() {
    Diff::new(entry!(
        0x00de_7f20,
        constraint_drawers_ops::display::draw_hinge_axis(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .float_sweep(24)
    .setup(|e, _| scene(e))
    .goes_by_address(&[
        0x00e1_0a10,
        0x00de_47e0,
        0x00c7_f640,
        0x00de_4530,
        0x00de_44c0,
        0x00c7_f700,
        0x00ca_bb30,
    ])
    .run()
    .assert_same();
}
