//! Differential checks for Havok geometry, animation and solver entry points.
use engine as _;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::havok::{self, HAVOK};
fn buffers(e: &mut Engine) -> [u32; 8] {
    e.map(0x0100_0000, 0x0030_0000);
    for (p, n) in [
        (0x0101_2068, 1.),
        (0x0101_6248, 0.5),
        (0x0101_7718, 3.),
        (0x0104_da48, f32::MAX),
        (0x0104_e148, -f32::MAX),
        (0x0104_da4c, f32::EPSILON),
        (0x0107_18c0, 0.00001),
        (0x0104_f498, 1.4),
    ] {
        e.mem.set_f32(p, n);
    }
    for i in 0..4 {
        e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
        e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
    }
    e.mem.set_f32(0x0109_59f4, 1e-6);
    e.mem.set_f64(0x0102_17d0, 65535.);
    e.mem.set_f32(0x010c_d644, f32::from_bits(0x5a0e_1bca));
    e.mem.set_f32(0x010d_4080, f32::from_bits(0x3780_0080));
    for i in 0..4 {
        e.mem.set_f32(0x010c_7170 + 4 * i, 1.);
        e.mem
            .set_f32(0x011b_6de0 + 4 * i, f32::from_bits(0x3780_0080));
        e.mem.set_f32(0x010c_71c0 + 4 * i, 3.);
        e.mem.set_f32(0x010c_71d0 + 4 * i, 0.5);
        e.mem
            .set_u32(0x010c_4c10 + 4 * i, if i < 3 { u32::MAX } else { 0 });
    }
    let stream = e.mem.alloc(64);
    e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
    std::array::from_fn(|_| e.mem.alloc(0x1800))
}
fn array(e: &mut Engine, p: u32, len: u32) {
    e.mem.set_u32(p, p + 64);
    e.mem.set_u32(p + 4, len);
    e.mem.set_u32(p + 8, 0x8000_0080);
}
fn values(e: &mut Engine, p: u32, data: &[f32]) {
    for (k, v) in data.iter().enumerate() {
        e.mem.set_f32(p + 4 * u32::try_from(k).unwrap(), *v);
    }
}
fn router(e: &mut Engine) {
    let r = e.mem.alloc(64);
    let scratch = e.mem.alloc(8192);
    e.mem.set_u32(r, scratch);
    e.register_double(0x00c8_5750, move |_, _| r.into_ret());
}
#[test]
fn query_frames_intersects_obb() {
    Diff::new(entry!(0x00e5_cf00,havok::query_frames::intersects_obb(Ptr, Ptr, Ptr, Ptr) -> bool))
        .goes_by_address(&[0x00e647e0])
        .stack_bytes(16)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, _, _, _, _] = buffers(e);
            e.mem.set_u32(a + 32, b);
            e.register_double(0x00e647e0, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            args![a, b, c, d].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn query_frames_collect_bounds() {
    Diff::new(entry!(
        0x00e5_cf40,
        havok::query_frames::collect_bounds(u32, u32, u32)
    ))
    .goes_by_address(&[0x00e64f00])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e64f00, |_, _| Ret::default());
        args![a, b, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_collect_mesh() {
    Diff::new(entry!(
        0x00e5_cf70,
        havok::query_frames::collect_mesh(Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00e65e70, 0x00e65d90, 0x00e65ea0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e65e70, |_, _| Ret::default());
        e.register_double(0x00e65d90, |_, _| Ret::default());
        e.register_double(0x00e65ea0, |_, _| Ret::default());
        args![a, b, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_collect_property() {
    Diff::new(entry!(
        0x00e5_cfb0,
        havok::query_frames::collect_property(Ptr, u32)
    ))
    .goes_by_address(&[0x00e65ee0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e65ee0, |_, _| Ret::default());
        args![a, 42u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_query_obb() {
    Diff::new(entry!(
        0x00e5_cfe0,
        havok::query_frames::query_obb(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .goes_by_address(&[0x00dd1bf0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00dd1bf0, |_, _| Ret::default());
        args![a, b, c, 0.25f32, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_query_aabb() {
    Diff::new(entry!(
        0x00e5_d010,
        havok::query_frames::query_aabb(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00dd1da0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00dd1da0, |_, _| Ret::default());
        args![a, b, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_modify_aabb() {
    Diff::new(entry!(
        0x00e5_d040,
        havok::query_frames::modify_aabb(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00e67230])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e67230, |_, _| Ret::default());
        args![a, b, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_collection_child() {
    Diff::new(entry!(0x00e6_0690,havok::mesh_pieces::collection_child(Ptr, u32, Ptr) ->u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, u, v, w, _] = buffers(e);
            e.mem.set_u32(a + 32, b);
            e.mem.set_u32(a + 36, c);
            e.mem.set_u32(a + 40, 1);
            e.mem.set_u32(b + 16, d);
            e.mem.set_u32(d + 20, 0x0200_0000);
            e.mem.set_u32(c, 7);
            e.mem.set_u32(u, v);
            e.register_double(0x0200_0000, move |_, _| u.into_ret());
            e.mem.set_u32(a + 12, b);
            e.mem.set_u32(a + 16, c);
            args![a, 0u32, w].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_indexed_vertices() {
    Diff::new(entry!(
        0x00e6_0730,
        havok::mesh_pieces::indexed_vertices(Ptr, Ptr, i32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.mem.set_u32(a + 36, c);
        e.mem.set_u32(a + 40, 1);
        e.mem.set_u32(b + 16, d);
        e.mem.set_u32(d + 20, 0x0200_0000);
        e.mem.set_u32(c, 7);
        e.mem.set_u32(u, v);
        e.register_double(0x0200_0000, move |_, _| u.into_ret());
        e.mem.set_u16(w, 2);
        values(e, u + 64, &[1., 2., 3., 4.]);
        args![a, w, 2i32, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_support() {
    Diff::new(entry!(
        0x00e6_08d0,
        havok::mesh_pieces::support(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.mem.set_u32(a + 36, c);
        e.mem.set_u32(a + 40, 1);
        e.mem.set_u32(b + 16, d);
        e.mem.set_u32(d + 20, 0x0200_0000);
        e.mem.set_u32(c, 7);
        e.mem.set_u32(u, v);
        e.register_double(0x0200_0000, move |_, _| u.into_ret());
        e.mem.set_u32(v + 56, 0x0200_0010);
        e.mem.set_f32(w, 1.);
        e.register_double(0x0200_0010, |e, a| {
            e.mem.set_f32(a[2], 5.);
            Ret::default()
        });
        args![a, w, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_cast() {
    Diff::new(entry!(0x00e6_09c0,havok::mesh_pieces::cast(Ptr, Ptr, Ptr, Ptr) ->Ptr))
        .family(&HAVOK)
        .local_at(0x0200_0010, 1, 1)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            e.mem.set_u32(a + 32, b);
            e.mem.set_u32(a + 36, c);
            e.mem.set_u32(a + 40, 1);
            e.mem.set_u32(b + 16, d);
            e.mem.set_u32(d + 20, 0x0200_0000);
            e.mem.set_u32(c, 7);
            e.mem.set_u32(u, v);
            e.register_double(0x0200_0000, move |_, _| u.into_ret());
            e.mem.set_u32(v + 32, 0x0200_0010);
            e.register_double(0x0200_0010, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            args![a, w, x, c].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_collect() {
    Diff::new(entry!(
        0x00e6_0b00,
        havok::mesh_pieces::collect(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.mem.set_u32(a + 36, c);
        e.mem.set_u32(a + 40, 1);
        e.mem.set_u32(b + 16, d);
        e.mem.set_u32(d + 20, 0x0200_0000);
        e.mem.set_u32(c, 7);
        e.mem.set_u32(u, v);
        e.register_double(0x0200_0000, move |_, _| u.into_ret());
        e.mem.set_u32(v + 36, 0x0200_0010);
        e.register_double(0x0200_0010, |_, _| Ret::default());
        args![a, w, x, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_destroy_collection() {
    Diff::new(entry!(0x00e6_0c20,havok::mesh_pieces::destroy_collection(Ptr, u8) ->Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, _, _, _, _, _, _, _] = buffers(e);

            args![a + 20, 0u8].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_spheres() {
    Diff::new(entry!(0x00e6_06e0,havok::mesh_pieces::spheres(Ptr, Ptr) ->u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, _, _, _, _, _] = buffers(e);
            e.mem.set_u32(a + 24, b);
            e.mem.set_u32(a + 28, 2);
            e.mem.set_f32(a + 16, 0.5);
            values(e, b, &[1., 2., 3., 0., -2., 4., 5., 1.]);
            args![a, c].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_world_bounds() {
    Diff::new(entry!(
        0x00e6_0800,
        havok::mesh_pieces::world_bounds(Ptr, Ptr, f32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 24, b);
        e.mem.set_u32(a + 28, 2);
        e.mem.set_f32(a + 16, 0.5);
        values(e, b, &[1., 2., 3., 0., -2., 4., 5., 1.]);
        for k in 0..3 {
            e.mem.set_f32(c + 20 * k, 1.);
        }
        args![a, c, 0.25f32, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn primitive_indices_consecutive() {
    Diff::new(entry!(
        0x00e6_0e40,
        havok::primitive_indices::consecutive(i32, i32, i32, Ptr)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, _] = buffers(e);
        router(e);
        array(e, b, 1);
        for k in 0..6 {
            e.mem.set_u32(a + 4 * k, 3 + k);
        }
        e.mem.set_u8(a + 20, 0);
        args![4i32, 5i32, 7i32, b].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn primitive_indices_words() {
    Diff::new(entry!(
        0x00e6_0f50,
        havok::primitive_indices::append_word_indices(i32, Ptr, i32, i32, Ptr)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, _] = buffers(e);
        router(e);
        array(e, b, 1);
        for k in 0..6 {
            e.mem.set_u32(a + 4 * k, 3 + k);
        }
        e.mem.set_u8(a + 20, 0);
        args![4i32, a, 5i32, 7i32, b].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn primitive_indices_shorts() {
    Diff::new(entry!(
        0x00e6_1090,
        havok::primitive_indices::shorts(i32, Ptr, i32, i32, Ptr)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, _] = buffers(e);
        router(e);
        array(e, b, 1);
        for k in 0..6 {
            e.mem.set_u32(a + 4 * k, 3 + k);
        }
        e.mem.set_u8(a + 20, 0);
        args![4i32, a, 5i32, 7i32, b].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn primitive_indices_primitive() {
    Diff::new(entry!(
        0x00e6_1280,
        havok::primitive_indices::primitive(Ptr, Ptr)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, _] = buffers(e);
        router(e);
        array(e, b, 1);
        for k in 0..6 {
            e.mem.set_u32(a + 4 * k, 3 + k);
        }
        e.mem.set_u8(a + 20, 0);
        args![a, b].to_vec()
    })
    .goes_by_address(&[0x00e6_0e40])
    .run()
    .assert_same();
}
#[test]
fn primitive_indices_triangle_count() {
    Diff::new(entry!(0x00e6_13f0,havok::primitive_indices::triangle_count(Ptr) ->i32))
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, _, _, _, _, _] = buffers(e);
            e.mem.set_u32(a + 12, b);
            e.mem.set_u32(a + 16, 2);
            e.mem.set_u32(b, c);
            e.mem.set_u32(b + 4, c + 32);
            e.register_double(0x00e6_73f0, |_, _| 3u32.into_ret());
            e.register_double(0x00e6_7420, |_, _| Ret::default());
            args![a].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn primitive_indices_triangle() {
    Diff::new(entry!(
        0x00e6_1420,
        havok::primitive_indices::triangle(Ptr, u32, u32, u32, u32)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a + 12, b);
        e.mem.set_u32(a + 16, 2);
        e.mem.set_u32(b, c);
        e.mem.set_u32(b + 4, c + 32);
        e.register_double(0x00e6_73f0, |_, _| 3u32.into_ret());
        e.register_double(0x00e6_7420, |_, _| Ret::default());
        args![a, 4u32, d, u, v].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn triangle_features_barycentric() {
    Diff::new(entry!(
        0x00e6_1a10,
        havok::triangle_features::barycentric(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        values(e, a, &[0.25, 0.5, 0.]);
        values(e, b, &[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
        e.mem.set_f32(c + 4, 1.);
        e.mem.set_f32(d + 8, 1.);
        args![a, b, c, d, u].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn triangle_features_reciprocal_gram() {
    Diff::new(entry!(
        0x00e6_1d30,
        havok::triangle_features::reciprocal_gram(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        values(e, a, &[0.25, 0.5, 0.]);
        values(e, b, &[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
        e.mem.set_f32(c + 4, 1.);
        e.mem.set_f32(d + 8, 1.);
        args![b, u].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn triangle_features_closest_feature() {
    Diff::new(entry!(0x00e6_2100,havok::triangle_features::closest_feature(Ptr, Ptr, Ptr, Ptr, Ptr) ->u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, u, _, _, _] = buffers(e);
            values(e, a, &[0.25, 0.5, 0.]);
            values(e, b, &[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
            e.mem.set_f32(c + 4, 1.);
            e.mem.set_f32(d + 8, 1.);
            args![a, b, c, d, u].to_vec()
        })
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .run()
        .assert_same();
}
#[test]
fn mopp_regions_query_planes() {
    Diff::new(entry!(
        0x00e5_d070,
        havok::mopp_regions::query_planes(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1.);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_split_planes() {
    Diff::new(entry!(
        0x00e5_d360,
        havok::mopp_regions::split_planes(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1.);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_query_sphere() {
    Diff::new(entry!(
        0x00e5_d650,
        havok::mopp_regions::query_sphere(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1.);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_split_sphere() {
    Diff::new(entry!(
        0x00e5_d710,
        havok::mopp_regions::split_sphere(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1.);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_walk_planes() {
    Diff::new(entry!(
        0x00e5_d7d0,
        havok::mopp_regions::walk_planes(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a, u);
        e.mem.set_u32(a + 16, v);
        array(e, u, 0);
        array(e, v, 0);
        e.mem.set_u8(c, 52);
        e.mem.set_u32(b, 7);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_partition_planes() {
    Diff::new(entry!(
        0x00e5_e430,
        havok::mopp_regions::partition_planes(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a, u);
        e.mem.set_u32(a + 16, v);
        array(e, u, 0);
        array(e, v, 0);
        e.mem.set_u8(c, 52);
        e.mem.set_u32(b, 7);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_walk_sphere() {
    Diff::new(entry!(
        0x00e5_f070,
        havok::mopp_regions::walk_sphere(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a, u);
        e.mem.set_u32(a + 16, v);
        array(e, u, 0);
        array(e, v, 0);
        e.mem.set_u8(c, 52);
        e.mem.set_u32(b, 7);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_partition_sphere() {
    Diff::new(entry!(
        0x00e5_fb50,
        havok::mopp_regions::partition_sphere(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a, u);
        e.mem.set_u32(a + 16, v);
        array(e, u, 0);
        array(e, v, 0);
        e.mem.set_u8(c, 52);
        e.mem.set_u32(b, 7);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
// The curve has six control points and two interior knots. Each case gets fresh arrays.
fn spline_fixture(e: &mut Engine) -> [u32; 8] {
    let buffers = buffers(e);
    let [a, b, c, d, u, v, w, _] = buffers;
    heap(e);
    crt(e);
    constants(e);
    array(e, a, 10);
    values(e, a + 64, &[0., 0., 0., 0., 1., 2., 3., 3., 3., 3.]);
    array(e, b, 6);
    array(e, c, 6);
    array(e, d, 10);
    array(e, u, 0);
    array(e, v, 0);
    for k in 0..6 {
        values(e, b + 64 + 16 * k, &[k as f32, (k % 2) as f32, 0., 0.]);
        e.mem.set_f32(c + 64 + 4 * k, 0.6 * k as f32);
    }
    e.mem.set_u32(w, 5);
    buffers
}

// Vector temporaries occupy 16 bytes. The byte returned by the span query is output only.
trait SplineCase {
    fn spline_case(self) -> Diff;
}
impl SplineCase for Diff {
    fn spline_case(self) -> Diff {
        self.local_at(0x7100_1000, 1, 4)
            .local_at(0x00e5_3160, 0, 16)
            .local_at(0x00e5_4630, 0, 16)
            .local_at(0x00e5_38a0, 4, 16)
            .local_at(0x00e5_48f0, 0, 0)
            .local_at(0x00e5_3300, 1, 16)
            .local_at(0x00e5_33a0, 0, 16)
            .local_at(0x00e5_32b0, 1, 16)
            .local_at(0x00e5_3350, 1, 16)
            .local_at(0x00e5_3260, 1, 16)
            .stack_bytes(16)
            .allow_nan_payloads()
            .max_calls(20_000)
    }
}
#[test]
fn spline_basis_basis() {
    Diff::new(entry!(
        0x00e5_38a0,
        havok::spline_basis::basis(i32, f32, i32, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [a, _, _, _, _, _, _, x] = spline_fixture(e);

        args![4i32, 1.5f32, 3i32, a, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn spline_basis_basis_derivatives() {
    Diff::new(entry!(
        0x00e5_3a80,
        havok::spline_basis::basis_derivatives(i32, f32, i32, i32, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [a, _, _, _, _, _, _, x] = spline_fixture(e);

        args![4i32, 1.5f32, 3i32, 2i32, a, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn spline_basis_single_basis() {
    Diff::new(entry!(0x00e5_4110,havok::spline_basis::single_basis(i32, i32, Ptr, i32, f32) ->f32))
        .spline_case()
        .setup(|e, _| {
            let [a, _, _, _, _, _, _, _] = spline_fixture(e);

            args![3i32, 9i32, a, 3i32, 1.5f32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn spline_basis_curve_derivatives() {
    Diff::new(entry!(
        0x00e5_44c0,
        havok::spline_basis::curve_derivatives(i32, i32, Ptr, Ptr, f32, i32, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, x] = spline_fixture(e);

        args![5i32, 3i32, a, b, 1.5f32, 2i32, x].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3830,
        0x00e5_3a80,
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_31a0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_basis_curve_point() {
    Diff::new(
        entry!(0x00e5_4630,havok::spline_basis::curve_point(Ptr, i32, i32, Ptr, Ptr, f32) ->Ptr),
    )
    .spline_case()
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, x] = spline_fixture(e);

        args![x, 5i32, 3i32, a, b, 1.5f32].to_vec()
    })
    .goes_by_address(&[0x00e5_3830, 0x00e5_38a0, 0x00e5_33a0, 0x00e5_31a0])
    .run()
    .assert_same();
}
#[test]
fn spline_basis_sample_curve() {
    Diff::new(entry!(
        0x00e5_46e0,
        havok::spline_basis::sample_curve(i32, i32, Ptr, Ptr, i32, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = spline_fixture(e);

        args![5i32, 3i32, a, b, 5i32, c, d].to_vec()
    })
    .goes_by_address(&[0x00e5_4630, 0x00e5_3180])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_closest() {
    Diff::new(entry!(0x00e5_4cb0,havok::spline_distance::closest(i32, i32, Ptr, Ptr, Ptr, i32, i32, f32, f32) ->f32)).spline_case()

        .setup(|e, _| {
            let [a, b, _, _, _, _, _, _]=spline_fixture(e);

            args![5i32, 3i32, a, b, b + 96, 8i32, 3i32, 0.01f32, 0.01f32].to_vec()
        })
        .goes_by_address(&[0x00e5_4630, 0x00e5_4b20, 0x00e5_3160, 0x00e5_44c0, 0x00e5_31d0, 0x00e5_4ae0, 0x00e5_4b50, 0x00e5_35a0, 0x00e5_4ad0])
        .run()
        .assert_same();
}
#[test]
fn spline_distance_distances() {
    Diff::new(entry!(
        0x00e5_4fa0,
        havok::spline_distance::distances(
            i32, Ptr, i32, i32, Ptr, Ptr, Ptr, Ptr, i32, i32, f32, f32, u8
        )
    ))
    .spline_case()
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = spline_fixture(e);

        args![5i32, b, 5i32, 3i32, a, b, d, c, 8i32, 3i32, 0.01f32, 0.01f32, 0u8].to_vec()
    })
    .goes_by_address(&[0x00e5_4630, 0x00e5_32b0, 0x00e5_4ae0])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_uniform() {
    Diff::new(entry!(0x00e5_5080,havok::spline_distance::uniform(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, f32) ->Ptr)).spline_case()

        .setup(|e, _| {
            let [a, b, c, _, _, _, _, x]=spline_fixture(e);

            args![x, 5i32, 3i32, b, a, 5i32, b, c, 0.1f32].to_vec()
        })
        .goes_by_address(&[0x00e5_4630, 0x00e5_4b20])
        .run()
        .assert_same();
}
#[test]
fn spline_distance_individual() {
    Diff::new(entry!(0x00e5_5140,havok::spline_distance::individual(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, Ptr) ->Ptr)).spline_case()

        .setup(|e, _| {
            let [a, b, c, d, _, _, _, x]=spline_fixture(e);

            args![x, 5i32, 3i32, b, a, 5i32, b, c, d].to_vec()
        })
        .goes_by_address(&[0x00e5_4630, 0x00e5_4b20])
        .run()
        .assert_same();
}
#[test]
fn spline_distance_search() {
    Diff::new(entry!(0x00e5_5200,havok::spline_distance::search(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, f32) ->Ptr)).spline_case()

        .setup(|e, _| {
            let [a, b, _, _, _, _, _, x]=spline_fixture(e);

            args![x, 5i32, 3i32, b, a, 5i32, b, 0.1f32].to_vec()
        })
        .goes_by_address(&[0x00e5_4cb0, 0x00e5_4630, 0x00e5_4b20])
        .run()
        .assert_same();
}
#[test]
fn spline_arrays_chord_parameters() {
    Diff::new(entry!(
        0x00e5_68f0,
        havok::spline_arrays::chord_parameters(i32, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [_, b, _, d, _, _, _, _] = spline_fixture(e);

        args![5i32, b, d].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_32b0, 0x00e5_4ae0])
    .run()
    .assert_same();
}
#[test]
fn spline_arrays_repeat_knots() {
    Diff::new(entry!(0x00e5_7210,havok::spline_arrays::repeat_knots(Ptr, i32) ->i32))
        .spline_case()
        .setup(|e, _| {
            let [a, _, _, _, _, _, _, _] = spline_fixture(e);

            args![a, 9i32].to_vec()
        })
        .goes_by_address(&[0x00e5_4840, 0x00c8_5750])
        .run()
        .assert_same();
}
#[test]
fn spline_arrays_compact_knots() {
    Diff::new(entry!(0x00e5_7370,havok::spline_arrays::compact_knots(Ptr, i32) ->i32))
        .spline_case()
        .setup(|e, _| {
            let [a, _, _, _, _, _, _, _] = spline_fixture(e);

            args![a, 9i32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}
#[test]
fn spline_arrays_spans_covered() {
    Diff::new(entry!(0x00e5_7490,havok::spline_arrays::spans_covered(Ptr, i32, i32, Ptr, i32, Ptr, f32) ->Ptr)).spline_case()

        .setup(|e, _| {
            let [a, _, c, _, _, _, _, x]=spline_fixture(e);

            args![x, 5i32, 3i32, a, 5i32, c, 0.05f32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e5_3830, 0x00e5_48f0])
        .run()
        .assert_same();
}
#[test]
fn spline_input_by_chords() {
    Diff::new(entry!(
        0x00e5_8210,
        havok::spline_input::by_chords(i32, Ptr, i32, f32, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [_, b, _, _, u, v, w, _] = spline_fixture(e);

        args![5i32, b, 2i32, 0.2f32, w, u, v].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_68f0, 0x00e5_7d60])
    .run()
    .assert_same();
}
#[test]
fn spline_input_by_parameters() {
    Diff::new(entry!(
        0x00e5_8310,
        havok::spline_input::by_parameters(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [_, b, c, _, u, v, w, _] = spline_fixture(e);

        args![5i32, b, c, 2i32, 0.2f32, w, u, v].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_7d60])
    .run()
    .assert_same();
}
#[test]
fn spline_input_fit_arrays() {
    Diff::new(entry!(
        0x00e5_8440,
        havok::spline_input::fit_arrays(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .local_at(0x00e5_8310, 5, 0)
    .local_at(0x00e5_7d60, 6, 0)
    .local_at(0x00e5_6a00, 0, 4)
    .local_at(0x00e5_5cf0, 0, 4)
    .setup(|e, _| {
        let [_, b, c, _, u, v, w, x] = spline_fixture(e);

        args![6i32, c + 64, b + 64, 2i32, 0.2f32, w, u, x, v].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_3160, 0x00e5_3590, 0x00e5_8310])
    .run()
    .assert_same();
}
#[test]
fn spline_input_fit_points() {
    Diff::new(entry!(
        0x00e5_8740,
        havok::spline_input::fit_points(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .setup(|e, _| {
        let [_, b, c, _, u, v, w, x] = spline_fixture(e);

        args![6i32, c + 64, b + 64, 2i32, 0.2f32, w, u, x, v].to_vec()
    })
    .goes_by_address(&[0x00e5_8440])
    .run()
    .assert_same();
}
#[test]
fn spline_removal_trial() {
    Diff::new(
        entry!(0x00e5_52f0,havok::spline_removal::trial(i32, i32, Ptr, Ptr, f32, i32, i32) ->f32),
    )
    .spline_case()
    .setup(|e, _| {
        let [a, b, _, _, _, _, _, _] = spline_fixture(e);

        args![5i32, 3i32, a, b, 1.0f32, 4i32, 1i32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_32b0,
        0x00e5_3350,
        0x00e5_3260,
        0x00e5_4ba0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_removal_errors() {
    Diff::new(entry!(
        0x00e5_55f0,
        havok::spline_removal::errors(i32, i32, Ptr, Ptr, Ptr, i32, i32)
    ))
    .spline_case()
    .setup(|e, _| {
        let [a, b, _, d, _, _, _, _] = spline_fixture(e);

        args![5i32, 3i32, a, b, d, 4i32, 5i32].to_vec()
    })
    .goes_by_address(&[0x00e5_48f0, 0x00e5_47d0, 0x00e5_52f0])
    .run()
    .assert_same();
}
#[test]
fn spline_removal_remove() {
    Diff::new(entry!(0x00e5_56f0,havok::spline_removal::remove(i32, i32, Ptr, Ptr, f32, i32, i32, i32, f32) ->i32)).spline_case()

        .setup(|e, _| {
            let [a, b, _, _, _, _, _, _]=spline_fixture(e);

            args![5i32, 3i32, a, b, 1.0f32, 4i32, 1i32, 1i32, 1.0f32].to_vec()
        })
        .goes_by_address(&[0x00e5_3160, 0x00e5_3180, 0x00e5_33a0, 0x00e5_32b0, 0x00e5_3350, 0x00e5_3260, 0x00e5_4ba0])
        .run()
        .assert_same();
}
#[test]
fn spline_fit_least_squares() {
    Diff::new(entry!(0x00e5_7620,havok::spline_fit::least_squares(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, f32, f32) ->Ptr)).spline_case()
        .local_at(0x00e5_7490, 0, 0)
        .local_at(0x00e5_90f0, 0, 0)
        .local_at(0x00e5_5080, 0, 0)
        .local_at(0x00c9_08c0, 1, 12)
        .local_at(0x00e5_5080, 3, 12)
        .local_at(0x00d9_ec10, 1, 12)
        .local_at(0x00e5_4630, 4, 12)

        .setup(|e, _| {
            let [a, b, c, _, _, v, _, x]=spline_fixture(e);

            args![x, 5i32, 3i32, v, a, 5i32, b, c, 0.1f32, 0.01f32].to_vec()
        })
        .goes_by_address(&[
            0x00e5_8b50,
            0x00e5_4110,
            0x00e5_8c30,
            0x00e5_8cf0,
            0x00c8_5750,
            0x00e5_3160,
            0x00e5_3180,
            0x00e5_33a0,
            0x00e5_32b0,
            0x00e5_31a0,
            0x00e5_3590,
            0x00e5_8780,
            0x00e5_7490,
            0x00e5_87a0,
            0x00e5_8d90,
            0x00e5_3580,
            0x00e5_90f0,
            0x00c9_08c0,
            0x00e5_5080,
            0x00d9_ec10,
            0x00c7_b0f0,
            0x00e5_8b90,
        ])
        .run()
        .assert_same();
}
#[test]
fn spline_fit_reduce() {
    Diff::new(entry!(0x00e5_6a00,havok::spline_fit::reduce(Ptr, i32, Ptr, Ptr, i32, Ptr, Ptr, f32, u32) ->i32)).spline_case()

        .setup(|e, _| {
            let [a, b, c, d, _, _, w, _]=spline_fixture(e);

            args![w, 3i32, a, b, 5i32, c, d, 0.1f32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e5_55f0, 0x00e5_4930, 0x00e5_47d0, 0x00e5_4750, 0x00e5_4110])
        .run()
        .assert_same();
}
#[test]
fn spline_fit_fit() {
    Diff::new(entry!(
        0x00e5_7d60,
        havok::spline_fit::fit(i32, Ptr, Ptr, u8, i32, f32, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .local_at(0x00e5_7620, 0, 0)
    .setup(|e, _| {
        let [_, b, c, _, u, v, w, _] = spline_fixture(e);

        args![5i32, b, c, 0u8, 2i32, 0.2f32, w, u, v].to_vec()
    })
    .goes_by_address(&[
        0x00c8_5750,
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_6a00,
        0x00e5_7210,
        0x00e5_7620,
        0x00e5_7370,
        0x00e5_5cf0,
        0x00e5_4fa0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_fit_elevate() {
    Diff::new(entry!(
        0x00e5_5cf0,
        havok::spline_fit::elevate(Ptr, i32, Ptr, Ptr, i32)
    ))
    .spline_case()
    .local_at(0x00d9_ec10, 0, 12)
    .local_at(0x00d9_ec10, 1, 12)
    .setup(|e, _| {
        let [a, b, _, _, _, _, w, _] = spline_fixture(e);

        args![w, 3i32, a, b, 1i32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3160,
        0x00e5_4840,
        0x00c8_5750,
        0x00e5_3130,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_3260,
        0x00d9_ec10,
    ])
    .run()
    .assert_same();
}
#[test]
fn principal_axes_principal_axes() {
    Diff::new(entry!(0x00d5_a6e0,havok::principal_axes::principal_axes(u32, u32, i32) ->u32))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let [a, b, c, _, _, _, _, _] = buffers(e);
            crt(e);
            array(e, a, 4);
            for k in 0..3 {
                e.mem.set_f32(a + 80 + k * 20, 1.);
                e.mem.set_f32(c + 20 * k, 1.);
            }
            e.mem.set_f64(0x0101_2070, 1.);
            e.mem.set_f64(0x0101_a6b0, -1.);
            if case.word(0) != 0 {
                values(e, c, &[4., 1., 2., 0., 1., 3., 0., 0., 2., 0., 1., 0.]);
            }
            args![b, c, 30i32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn box_geometry_search_step() {
    Diff::new(entry!(0x00d5_b640,havok::box_geometry::search_step(u32, u32, u32, u32, f32, u32, i32) -> f32))
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, _, c, d, _, _, _, _] = buffers(e);
            router(e);
            array(e, a, 4);
            for k in 0..3 {
                e.mem.set_f32(a + 80 + k * 20, 1.);
                e.mem.set_f32(c + 20 * k, 1.);
            }
            args![c, 16u32, a + 64, 4u32, 0.1f32, d, 1i32].to_vec()
        })
        .goes_by_address(&[0x00d5_b0c0, 0x00d5_b440])
        .run()
        .assert_same();
}
#[test]
fn box_geometry_is_box() {
    Diff::new(entry!(0x00d5_c6d0,havok::box_geometry::is_box(u32, u32, u32, f32) -> bool))
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, _, _, _, _, _] = buffers(e);
            heap(e);
            e.register_double(0x00d5_c060, |_, _| Ret::default());
            crt(e);
            array(e, a, 4);
            for k in 0..3 {
                e.mem.set_f32(a + 80 + k * 20, 1.);
                e.mem.set_f32(c + 20 * k, 1.);
            }
            args![a, b, c, 0.1f32].to_vec()
        })
        .goes_by_address(&[0x00d5_c060, 0x00c8_5750, 0x00c9_0940])
        .run()
        .assert_same();
}
#[test]
fn box_geometry_oriented_box() {
    Diff::new(entry!(
        0x00d5_d270,
        havok::box_geometry::oriented_box(u32, u32, u32, i32)
    ))
    .goes_by_address(&[
        0x00d5a5e0, 0x00d5c6d0, 0x00d5ae60, 0x00d5c1a0, 0x00d5ac50, 0x00cce530,
    ])
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        router(e);
        array(e, a, 4);
        for k in 0..3 {
            e.mem.set_f32(a + 80 + k * 20, 1.);
            e.mem.set_f32(c + 20 * k, 1.);
        }
        e.register_double(0x00d5a5e0, |_, _| Ret::default());
        e.register_double(0x00d5c6d0, |_, _| Ret::default());
        e.register_double(0x00d5ae60, |_, _| Ret::default());
        e.register_double(0x00d5c1a0, |_, _| Ret::default());
        e.register_double(0x00d5ac50, |_, _| Ret::default());
        e.register_double(0x00cce530, |_, _| Ret::default());
        args![a, b, c, 0i32].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn solver_solve_step_jacobians() {
    Diff::new(entry!(
        0x00d8_aac0,
        havok::solver::solve_step_jacobians(u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .ignore_calls(&[0x005d_bf20, 0x00c7_f750])
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_u8(0x0126_9204, 1);
        e.mem.set_u8(b, 1);
        e.mem.set_u16(b + 6, 1);
        e.mem.set_u8(b + 16, 26);
        e.mem.set_f32(b + 20, 2.);
        e.mem.set_f32(a + 48, 0.25);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn solver_solve_by_steps() {
    Diff::new(
        entry!(0x00d8_fb70,havok::solver::solve_by_steps(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .ignore_calls(&[0x005d_bf20, 0x00c7_f750])
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_u8(0x0126_9204, 1);
        e.mem.set_u8(b, 1);
        e.mem.set_u16(b + 6, 1);
        e.mem.set_u8(b + 16, 26);
        e.mem.set_f32(b + 20, 2.);
        e.mem.set_f32(a + 48, 0.25);
        args![a, 2u32, 0u32, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn solver_output_export_rows() {
    Diff::new(entry!(
        0x00de_f570,
        havok::solver_output::export_rows(u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_f32(a, 0.25);
        e.mem.set_u8(c, 3);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn face_pair_closest_pair() {
    Diff::new(entry!(
        0x00e2_d6c0,
        havok::face_pair::closest_pair(u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_u32(a + 16, 1);
        e.mem.set_u32(b + 16, 2);
        e.mem.set_u32(d, a + 0xf70);
        e.mem.set_u32(u, b + 0xfc0);
        e.mem.set_f32(a + 0xf70, 1.);
        e.mem.set_f32(b + 0xfc0, 1.);
        e.mem.set_f32(a + 0xfb0, 2.);
        e.mem.set_f32(b + 0x1000, 1.);
        args![a, b, c, d, u].to_vec()
    })
    .goes_by_address(&[0x00ed_2808, 0x00ed_2795])
    .run()
    .assert_same();
}
#[test]
fn ray_packets_split_float() {
    Diff::new(entry!(
        0x00e2_bbd0,
        havok::ray_packets::split_float(
            u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
            u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u16(b + 36, 0x8000);
        e.mem.set_u32(x + 32, 9);
        e.mem.set_u32(x + 64, 8);
        args![
            a,
            b,
            0u32,
            c,
            d,
            u,
            v,
            0u32,
            w,
            x,
            1u32,
            3u32,
            1u32,
            1u32,
            x + 16,
            x + 32,
            x + 48,
            x + 64,
            x + 80,
            x + 144
        ]
        .to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn ray_packets_split_packed() {
    Diff::new(entry!(
        0x00e2_c100,
        havok::ray_packets::split_packed(
            u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
            u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u16(b + 16, 0x8000);
        e.mem.set_u32(x + 32, 9);
        e.mem.set_u32(x + 64, 8);
        args![
            a,
            b,
            0u32,
            c,
            d,
            u,
            v,
            0u32,
            w,
            x,
            1u32,
            3u32,
            1u32,
            1u32,
            x + 16,
            x + 32,
            x + 48,
            x + 64,
            x + 80,
            x + 144
        ]
        .to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn ray_packets_cast_float() {
    Diff::new(entry!(
        0x00e2_c8a0,
        havok::ray_packets::cast_float(u32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00e4e3f0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        router(e);
        e.mem.set_u32(a + 16, v);
        e.mem.set_u16(v + 16, 0x8000);
        e.mem.set_u16(v + 36, 0x8000);
        e.register_double(0x00e4e3f0, |_, _| Ret::default());
        args![a, b, c, d, u, 0u32, 1u32].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e2_bbd0])
    .run()
    .assert_same();
}
#[test]
fn ray_packets_cast_packed() {
    Diff::new(entry!(
        0x00e2_cc30,
        havok::ray_packets::cast_packed(u32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00e4e3f0])
    .local_at(0x00e2_c100, 17, 4)
    .local_at(0x00e2_c100, 15, 4)
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        router(e);
        e.mem.set_u32(a + 16, v);
        e.mem.set_u16(v + 16, 0x8000);
        e.mem.set_u16(v + 36, 0x8000);
        e.register_double(0x00e4e3f0, |_, _| Ret::default());
        args![a, b, c, d, u, 0u32, 1u32].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e2_c100])
    .run()
    .assert_same();
}
#[test]
fn quantized_rays_sweep() {
    Diff::new(entry!(0x00df_2750,havok::quantized_rays::sweep(Ptr, Ptr, Ptr, Ptr, f32) ->Ptr))
        .local_at(0x0200_0004, 1, 1)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            for i in 0..4 {
                e.mem.set_u32(0x0126_8550 + 4 * i, u32::MAX);
            }
            values(e, 0x011b_9490, &[f32::from_bits(0x3780_0080); 4]);
            router(e);
            e.mem.set_u32(b, u);
            e.mem.set_u32(b + 12, 8);
            e.mem.set_u32(b + 28, v);
            e.mem.set_u32(u + 4, 1);
            for k in 0..3 {
                e.mem.set_f32(b + 64 + 4 * k, 65535.);
                e.mem.set_u16(v + 8 + k * 2, 8);
            }
            e.mem.set_u32(w, x);
            for i in [4, 8, 12] {
                e.mem.set_u32(x + i, 0x0200_0000 + i);
                e.register_double(0x0200_0000 + i, |_, _| Ret {
                    st0: 1.,
                    ..Ret::default()
                });
            }
            values(e, c, &[-1., 2., 3., 0., 10., 2., 3., 0.]);
            values(e, d, &[10., 2., 3., 0.]);
            args![a, b, c, w, 0.5f32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}
#[test]
fn quantized_rays_cast() {
    Diff::new(entry!(0x00d9_8ca0,havok::quantized_rays::cast(u32, u32, u32, u32, u32) ->u32))
        .local_at(0x0200_0004, 1, 1)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            for i in 0..4 {
                e.mem.set_u32(0x0126_8550 + 4 * i, u32::MAX);
            }
            router(e);
            e.mem.set_u32(b, u);
            e.mem.set_u32(b + 12, 8);
            e.mem.set_u32(b + 28, v);
            e.mem.set_u32(u + 4, 1);
            for k in 0..3 {
                e.mem.set_f32(b + 64 + 4 * k, 65535.);
                e.mem.set_u16(v + 8 + k * 2, 8);
            }
            e.mem.set_u32(w, x);
            for i in [4, 8, 12] {
                e.mem.set_u32(x + i, 0x0200_0000 + i);
                e.register_double(0x0200_0000 + i, |_, _| Ret {
                    st0: 1.,
                    ..Ret::default()
                });
            }
            values(e, c, &[-1., 2., 3., 0., 10., 2., 3., 0.]);
            values(e, d, &[10., 2., 3., 0.]);
            args![a, b, c, d, w].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}
#[test]
fn quantized_rays_packet() {
    Diff::new(
        entry!(0x00d9_9570,havok::quantized_rays::packet(u32, u32, u32, u32, u32, u32) ->u32),
    )
    .local_at(0x0200_0004, 2, 16)
    .local_at(0x0200_0008, 1, 16)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        for i in 0..4 {
            e.mem.set_u32(0x0126_8550 + 4 * i, u32::MAX);
        }
        router(e);
        e.mem.set_u32(b, u);
        e.mem.set_u32(b + 12, 8);
        e.mem.set_u32(b + 28, v);
        e.mem.set_u32(u + 4, 1);
        for k in 0..3 {
            e.mem.set_f32(b + 64 + 4 * k, 65535.);
            e.mem.set_u16(v + 8 + k * 2, 8);
        }
        e.mem.set_u32(w, x);
        for i in [4, 8, 12] {
            e.mem.set_u32(x + i, 0x0200_0000 + i);
            e.register_double(0x0200_0000 + i, |_, _| Ret {
                st0: 1.,
                ..Ret::default()
            });
        }
        values(e, c, &[-1., 2., 3., 0., 10., 2., 3., 0.]);
        values(e, d, &[10., 2., 3., 0.]);
        for i in 0..4 {
            e.mem.set_u32(0x0126_8460 + 4 * i, u32::MAX);
            e.mem.set_f32(c + 4 * i, -1.);
            e.mem.set_f32(d + 4 * i, 10.);
        }
        args![a, b, c, d, w, 0u32].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn terrain_cast_cast() {
    Diff::new(entry!(
        0x00d2_4b50,
        havok::terrain_cast::cast(Ptr, Ptr, u32, u8, f32, Ptr)
    ))
    .family(&HAVOK)
    .local_at(0x0200_0010, 1, 1)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_u32(0x010c_e358, 0x3800_0000);
        e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
        e.mem.set_u32(0x0104_e148, 0xff7f_ffee);
        e.mem.set_f32(0x0101_2068, 1.);
        e.mem.set_f32(0x0101_7718, 3.);
        e.mem.set_f32(0x0101_6248, 0.5);
        values(e, 0x011b_1bd0, &[196608.; 4]);
        values(e, 0x010e_c7f0, &[1.; 4]);
        e.mem.set_f32(0x0101_2054, -1.);
        e.mem.set_f64(0x0101_2070, 1.);
        e.mem.set_u32(a, d);
        e.mem.set_u32(d + 56, 0x0200_0010);
        e.mem.set_f64(0x0101_2070, 1.);
        let calls = std::cell::Cell::new(0);
        e.register_double(0x0200_0010, move |e, a| {
            e.mem.set_u8(a[1], calls.replace(1));
            Ret::default()
        });
        e.mem.set_u32(d + 52, 0x0200_0020);
        e.register_double(0x0200_0020, |_, _| Ret::default());
        e.mem.set_u32(c, u);
        e.mem.set_u32(u, 0x0200_0030);
        e.register_double(0x0200_0030, |e, a| {
            e.mem.set_f32(a[0] + 4, e.mem.f32(a[2] + 16));
            Ret::default()
        });
        e.mem.set_u32(a + 16, 8);
        e.mem.set_u32(a + 20, 8);
        values(e, a + 48, &[1.; 4]);
        values(e, b, &[2.5, 5., 3.5, 0., 2.5, -5., 3.5, 0.]);
        e.mem.set_f32(c + 4, 1.);
        args![a, b, 7u32, 0u8, 0.0f32, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn track_analysis_analyze() {
    Diff::new(entry!(
        0x00e4_f910,
        havok::track_analysis::analyze(u32, u32, u32, u8)
    ))
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, _, v, _, _] = buffers(e);
        router(e);
        for i in 0..4 {
            e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
        }
        e.mem.set_f32(0x010e_c620, 2.);
        e.mem.set_f64(0x0101_ffa0, f64::from(0.1f32));
        e.mem.set_f64(0x0106_b170, f64::from(-0.1f32));
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f64(0x0101_1590, 2.);
        e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
        e.mem.set_u32(0x0104_e148, 0xff7f_ffee);
        e.mem.set_f32(0x0101_2068, 1.);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(0x0101_7718, 3.);
        e.mem.set_f32(0x0104_da4c, f32::EPSILON);
        e.mem.set_f64(0x010c_9300, f64::from(f32::EPSILON));
        e.mem.set_u32(0x011b_e718, 0x0c04_0800);
        e.mem.set_u32(0x011b_e71c, 0x0e06_0a02);
        e.mem.set_u32(a, d);
        e.mem.set_u32(a + 4, 1);
        e.mem.set_u32(a + 8, 1);
        values(e, d, &[1., 2., 3., 0., 0., 0., 0., 1., 1., 1., 1., 0.]);
        for k in [12, 24, 36, 48, 60] {
            e.mem.set_u32(a + k, v + k);
            e.mem.set_f32(v + k, 0.1);
        }
        e.mem.set_f32(v + 24, 0.);
        e.mem.set_f32(v + 36, 2.);
        values(e, 0x010c_7170, &[1.; 4]);
        e.mem.set_f32(0x010c_71bc, 1.);
        args![a, b, c, 0u8].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
// Two fixed support points coincide after applying the translation. A nondegenerate
// tetrahedron exercises the transition to expansion, and size five forces a restart.
fn simplex_fixture(e: &mut Engine, size: u32) -> [u32; 3] {
    let [machine, out, code, points, first, second, shape_a, shape_b] = buffers(e);
    for offset in [0, 20, 40, 48] {
        e.mem.set_f32(machine + offset, 1.);
    }
    for (offset, ptr) in [
        (84, shape_a),
        (88, shape_b),
        (96, first),
        (100, second),
        (104, points),
        (108, size),
    ] {
        e.mem.set_u32(machine + offset, ptr);
    }
    e.mem.set_f32(machine + 80, 0.001);
    e.mem.set_u32(machine + 92, 19);
    e.mem.set_u32(code, 0xffff_ffff);
    for off in [0, 20, 40] {
        e.mem.set_f32(points + off, 1.);
    }
    for i in 0..3 {
        e.mem.set_u32(0x010c_4c10 + 4 * i, u32::MAX);
    }
    values(e, 0x010c_71c0, &[3.; 4]);
    values(e, 0x010c_71d0, &[0.5; 4]);
    values(e, 0x010c_7200, &[f32::EPSILON; 4]);
    values(e, 0x010e_c7f0, &[1.; 4]);
    for (shape, slot, x) in [(shape_a, 0x0200_0010, 1.), (shape_b, 0x0200_0020, 0.)] {
        e.mem.set_u32(shape, shape + 16);
        e.mem.set_u32(shape + 20, slot);
        e.register_double(slot, move |e, a| {
            values(e, a[2], &[x, 0., 0., 0.]);
            Ret::default()
        });
    }
    [machine, out, code]
}
#[test]
fn simplex_search_grow() {
    Diff::new(entry!(0x00e6_2d30,havok::simplex_search::grow(Ptr, Ptr, Ptr) ->u32))
        .family(&HAVOK)
        .stack_bytes(16)
        .inputs(&[Input::Of(&[0, 4, 5])])
        .setup(|e, case| simplex_fixture(e, case.word(0)).to_vec())
        .run()
        .assert_same();
}
#[test]
fn simplex_search_search() {
    Diff::new(entry!(0x00e6_3770,havok::simplex_search::search(Ptr, Ptr) ->u32))
        .family(&HAVOK)
        .stack_bytes(16)
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| simplex_fixture(e, case.word(0))[..2].to_vec())
        .run()
        .assert_same();
}
#[test]
fn foot_placement_place() {
    Diff::new(entry!(
        0x00cd_8d90,
        havok::foot_placement::place(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        values(e, 0x010c_71e0, &[-0.5; 4]);
        values(e, 0x010c_71c0, &[3.; 4]);
        values(e, 0x010c_71d0, &[0.5; 4]);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(0x0101_7718, 3.);
        e.mem.set_f32(0x0101_3ea4, 0.01);
        e.mem.set_f32(0x010c_71bc, 1.);
        e.mem.set_f32(0x0104_da48, f32::MAX);
        e.mem.set_f32(0x0101_7d00, 0.001);
        values(e, 0x010e_c7f0, &[1.; 4]);
        e.mem.set_u16(a + 24, 1);
        e.mem.set_f32(a + 96, 0.25);
        e.mem.set_f32(a + 104, 3.);
        e.mem.set_f32(a + 108, 100.);
        e.mem.set_f32(a + 112, -100.);
        e.mem.set_f32(a + 116, 0.125);
        e.mem.set_f32(a + 120, 0.375);
        e.mem.set_f32(a + 128, 2.);
        let bone = u + 48;
        values(e, bone + 32, &[1.; 4]);
        e.mem.set_u32(d + 16, u);
        e.mem.set_u32(d + 28, v);
        e.mem.set_f32(a + 72, 1.);
        e.mem.set_f32(a + 88, 1.);
        e.mem.set_f32(a + 124, 0.5);
        e.mem.set_f32(a + 176, 0.5);
        e.mem.set_f32(b + 8, 1.5);
        e.mem.set_f32(b + 28, 1.);
        e.mem.set_f32(b + 76, 1.);
        values(e, b + 80, &[1.; 4]);
        values(e, b + 48, &[1., 2., 3., 0.]);
        values(e, bone, &[1., 1., 1., 0.]);
        e.mem.set_f32(bone + 28, 1.);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn paired_rows_solve() {
    Diff::new(entry!(
        0x00e5_9a40,
        havok::paired_rows::solve(u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00df_22f0, 0x00e5_9340])
    .local_at(0x00e5_9340, 0, 0)
    .local_at(0x00e5_9340, 1, 16)
    .local_at(0x00e5_9340, 2, 0)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let enabled = case.word(0) != 0;
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f64(0x0101_2070, 1.0);
        e.mem.set_f64(0x0102_90b0, 0.25);
        e.mem.set_f64(0x010c_9300, f64::from(f32::EPSILON));
        e.mem.set_f64(0x0103_2980, f64::from(1e-4f32));
        e.mem.set_f32(0x0101_41cc, 1e-4);
        e.mem.set_f32(0x0105_6528, 1.1);
        e.mem.set_f32(0x010e_c9e8, -1.1);
        e.mem.set_f32(a, 0.25);
        e.mem.set_f32(a + 4, 4.);
        for (p, body) in [(c, u), (c + 96, v)] {
            e.mem.set_u8(p + 80, 1);
            e.mem.set_u32(p + 48, body);
            e.mem.set_u32(p + 52, body);
            e.mem.set_f32(p + 16, 1.);
            e.mem.set_f32(p + 36, 1.);
            e.mem.set_f32(p + 56, 1.);
            e.mem.set_f32(p + 68, 1.);
            values(e, body + 48, &[1.; 4]);
        }
        e.mem.set_f32(c + 224, 0.125);
        values(e, c + 256, &[1.; 4]);
        e.mem.set_f32(b + 100, 1.);
        e.mem.set_f32(b + 200, 1.);
        e.register_double(0x00ec_6040, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
        e.register_double(0x00df_22f0, move |e, a| {
            e.mem.set_u8(a[0], u8::from(enabled));
            Ret::default()
        });
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn convex_pair_closest() {
    Diff::new(entry!(0x00e4_c730,havok::convex_pair::closest(u32, u32, u32, u32) ->u32))
        .goes_by_address(&[0x004b_4ab0, 0x00c7_f700])
        .stack_bytes(16)
        .allow_nan_payloads()
        .max_calls(2000)
        .setup(|e, _| {
            let [a, b, c, d, u, v, _, _] = buffers(e);
            values(e, 0x010c_7170, &[1.; 4]);
            e.mem.set_f32(0x0101_2068, 1.);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.);
            for k in 0..3 {
                e.mem.set_f32(b + k * 20, 1.);
            }
            e.mem.set_f32(b + 80, 0.25);
            e.mem.set_u32(b + 64, d);
            e.mem.set_u32(b + 68, u);
            e.mem.set_u32(d, v);
            e.mem.set_u32(u, v);
            e.mem.set_u32(v + 4, 0x0200_0010);
            e.register_double(0x0200_0010, move |e, a| {
                e.mem.set_f32(a[2], if a[0] == d { 3. } else { 1. });
                Ret::default()
            });
            args![a, b, 0u32, c].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn continuous_impact_sweep_points() {
    Diff::new(entry!(
        0x00db_4e40,
        havok::continuous_impact::sweep_points(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_f32(a + 128, 1.);
        args![a, b, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn continuous_impact_find_impact() {
    Diff::new(entry!(
        0x00db_60c0,
        havok::continuous_impact::find_impact(Ptr, u32, u32, u32, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a, b);
        e.mem.set_u32(a + 4, c);
        e.mem.set_u32(b, d);
        e.mem.set_u32(c, d);
        e.mem.set_u32(d, d + 128);
        e.mem.set_u32(d + 188, 0x0200_0090);
        e.register_double(0x0200_0090, |_, _| Ret::default());
        e.mem.set_u32(b + 8, d);
        e.mem.set_u32(c + 8, d);
        e.mem.set_u32(a + 12, u);
        e.mem.set_u32(u + 96, v);
        e.mem.set_f32(a + 112, -100.);
        values(e, w, &[1., 0., 0., 9.]);
        let result = e.mem.alloc(0x4000);
        args![a, 1f32, 0f32, 3f32, x, w, result].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn continuous_impact_refine_impact() {
    Diff::new(entry!(
        0x00db_54b0,
        havok::continuous_impact::refine_impact(
            Ptr, Ptr, Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, Ptr
        )
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .setup(|e, _| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a, b);
        e.mem.set_u32(a + 4, c);
        e.mem.set_u32(b, d);
        e.mem.set_u32(c, d);
        e.mem.set_u32(d, d + 128);
        e.mem.set_u32(d + 188, 0x0200_0090);
        e.register_double(0x0200_0090, |_, _| Ret::default());
        e.mem.set_u32(b + 8, d);
        e.mem.set_u32(c + 8, d);
        e.mem.set_u32(a + 12, u);
        e.mem.set_u32(u + 96, v);
        e.mem.set_f32(a + 112, -100.);
        values(e, w, &[1., 0., 0., 9.]);
        let result = e.mem.alloc(0x4000);
        e.mem.set_f32(v, 1.);
        e.mem.set_f32(v + 16, 0.1);
        args![a, v, x, 0u32, w, u, 0f32, 1f32, 3f32, 1f32, result].to_vec()
    })
    .run()
    .assert_same();
}
const ROUTER: u32 = 0x7100_0000;
const ALLOCATOR: u32 = 0x7100_0100;
const ALLOCATOR_TABLE: u32 = 0x7100_0200;
const ALLOCATE: u32 = 0x7100_1000;
const FREE: u32 = 0x7100_1010;
const REALLOCATE: u32 = 0x7100_1020;
const BLOCK_FREE: u32 = 0x7100_1030;

fn heap(e: &mut Engine) {
    e.map(ROUTER, 0x1000);
    e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
    e.mem.set_u32(ALLOCATOR, ALLOCATOR_TABLE);
    e.mem.set_u32(ALLOCATOR_TABLE + 8, BLOCK_FREE);
    e.mem.set_u32(ALLOCATOR_TABLE + 0xc, ALLOCATE);
    e.mem.set_u32(ALLOCATOR_TABLE + 0x10, FREE);
    e.mem.set_u32(ALLOCATOR_TABLE + 0x14, REALLOCATE);
    e.register_double(0x00c8_5750, |_, _| Ret {
        eax: ROUTER,
        ..Ret::default()
    });
    e.register_double(ALLOCATE, |e, a| {
        let bytes = e.mem.u32(a[1]);
        Ret {
            eax: e.mem.alloc(bytes.max(4)),
            ..Ret::default()
        }
    });
    e.register_double(FREE, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(BLOCK_FREE, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(REALLOCATE, |e, a| {
        let fresh = e.mem.alloc(e.mem.u32(a[3]).max(4));
        let old = e.mem.bytes(a[1], a[2]);
        e.mem.write(fresh, &old);
        e.mem.free(a[1]);
        Ret {
            eax: fresh,
            ..Ret::default()
        }
    });
    // `hkArrayUtil::_reserve` (allocator, array, capacity, element size) and the growth
    // routine `00c90940` (allocator, array, element size): the array gets a block of the new
    // capacity with its elements copied.
    e.register_double(0x00c9_08c0, |e, a| {
        grow(e, a[1], a[2], a[3]);
        Ret::default()
    });
    e.register_double(0x00c9_0940, |e, a| {
        let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
        grow(e, a[1], (capacity * 2).max(4), a[2]);
        Ret::default()
    });
    e.register_double(0x00cc_0760, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0xc),
        ..Ret::default()
    });
    e.register_double(0x00db_bc00, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0x24),
        ..Ret::default()
    });
    e.register_double(0x00ec_61c0, |e, a| {
        for k in 0..a[2] {
            e.mem.set_u8(a[0] + k, a[1] as u8);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(0x00d9_ec10, |e, a| {
        // swaps the three words (data, size, capacity) of two array records
        for k in 0..3 {
            let mine = e.mem.u32(a[0] + 4 * k);
            let theirs = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, theirs);
            e.mem.set_u32(a[1] + 4 * k, mine);
        }
        Ret::default()
    });
    e.register_double(0x00c7_b0f0, |e, a| {
        // clearing a local array record (the exe's `00c7b0f0`): size 0, storage freed
        let data = e.mem.u32(a[0]);
        let capacity = e.mem.u32(a[0] + 8);
        if capacity & 0x8000_0000 == 0 && data != 0 {
            e.mem.free(data);
        }
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0x8000_0000);
        Ret::default()
    });
}

fn grow(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let old_capacity = e.mem.u32(array + 8);
    let fresh = e.mem.alloc((capacity * element_size).max(4));
    let old = e.mem.bytes(data, size * element_size);
    e.mem.write(fresh, &old);
    if old_capacity & 0x8000_0000 == 0 && data != 0 {
        e.mem.free(data);
    }
    e.mem.set_u32(array, fresh);
    e.mem.set_u32(array + 8, capacity);
}

/// `ceil` (`00ec9e10`, a `double` on the stack) and the square root (`00ec6040`, `ST0`).
fn crt(e: &mut Engine) {
    e.register_double(0x00ec_9e10, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).ceil(),
        ..Ret::default()
    });
    e.register_double(0x00ec_6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
}

/// The exe's constants the code reads (the data sections are not mapped in tests): the large
/// float `0x7f7fffee` and its negative, the same as doubles, 1e-5, 1e-6, 1e-4, the sign mask,
/// 16777216.0, and the widened 1.1 and 0.001.
fn constants(e: &mut Engine) {
    for (address, bits) in [
        (0x010e_c990u32, 0x7f7f_ffeeu32),
        (0x0104_da48, 0x7f7f_ffee),
        (0x0104_e148, 0xff7f_ffee),
        (0x0107_18c0, 0x3727_c5ac),
        (0x0109_59f4, 0x3586_37bd),
        (0x0101_41cc, 0x38d1_b717),
    ] {
        e.mem.set_u32(address, bits);
    }
    for (address, bits) in [
        (0x0104_e138u32, 0x47ef_fffd_c000_0000u64),
        (0x0104_e140, 0xc7ef_fffd_c000_0000),
        (0x0109_1c00, 0x4170_0000_0000_0000),
        (0x0102_90f8, 0x3ff1_9999_a000_0000),
        (0x0101_6978, 0x3f50_624d_e000_0000),
    ] {
        e.mem.set_u64(address, bits);
    }

    for k in 0..4 {
        e.mem.set_u32(0x0101_7d10 + 4 * k, 0x7fff_ffff);
    }
}
