//! Exercise array emitter slots, object selection and stream forwarding at both precisions.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::NiTArray;
use engine_typed::particles::{array_emitter, PARTICLES};

struct World {
    em: u32,
    ctx: u32,
    dst: u32,
    arr: u32,
    slot: u32,
    out: u32,
    pos: u32,
    vel: u32,
    obj: u32,
    kind: u32,
}

fn setup(e: &mut Engine, c: &Case) -> World {
    let kind = c.word(0);
    let populated = c.word(1) != 0;
    let em = e.mem.alloc(0x100);
    let ctx = e.mem.alloc(0x100);
    let dst = e.mem.alloc(0x100);
    let arr = em + 0x5c;
    let base = e.mem.alloc(16);
    let obj = e.mem.alloc(0x100);
    let table = e.mem.alloc(0x100);
    let slot = e.mem.alloc(4);
    let out = e.mem.alloc(4);
    let pos = e.mem.alloc(12);
    let vel = e.mem.alloc(12);
    e.mem.set_u32(em + 0x58, kind);
    e.mem.set_u32(arr + 4, base);
    e.mem.set_u16(arr + 8, 4);
    e.mem.set_u16(arr + 14, 2);
    e.mem.set_u32(obj, table);
    e.mem.set_u32(obj + 4, 5);
    e.mem.set_f32(obj + 0x8c, 2.25);
    e.mem.set_f32(obj + 0x98, 1.5);
    e.mem.set_u32(table + 12, 0x00ff_3000);
    e.mem.set_u32(table + 24, 0x00ff_3010);
    e.register(0x00ff_3000, |_, a| a[0].into_ret());
    e.register(0x00ff_3010, |_, _| 0u32.into_ret());
    if populated {
        e.mem.set_u32(base, obj);
        e.mem.set_u32(base + 8, obj);
        e.mem.set_u16(arr + 10, 3);
        e.mem.set_u16(arr + 12, 2);
        e.mem.set_u32(slot, obj);
        e.mem.set_u32(em + 0x54, obj);
    }
    for page in [0x0120_4000, 0x011f_4000, 0x0102_9000, 0x0101_2000] {
        e.map(page, 4096);
    }
    e.mem.set_f64(0x0102_9790, 32767.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_u32(0x0120_43c4, kind & 1);
    // Base class operations, stream and viewer calls, and allocator releases.
    for addr in [
        0x00c3_1b40,
        0x00c2_f4f0,
        0x00c3_1b60,
        0x00c3_1b80,
        0x00c3_1af0,
        0x00c3_1b10,
        0x00c3_1c90,
        0x00c3_1b20,
        0x00c3_1db0,
        0x00c3_1750,
        0x00a8_9af0,
        0x00a5_3c30,
        0x00aa_10f0,
        0x00aa_1460,
        0x00aa_4060,
        0x00ec_658f,
        0x00a5_9c60,
        0x00a7_d330,
        0x00a7_d5e0,
        0x0096_a610,
        0x00ec_6130,
        0x0040_6d00,
        0x00a7_b300,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register_double(0x00a5_bdd0, move |_, _| kind.into_ret());
    e.register_double(0x00ec_adb8, move |_, _| (kind * 10922).into_ret());
    e.register(0x004b_4500, |_, a| a[2].into_ret());
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(0x006e_5cc0, |e, a| {
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        a[0].into_ret()
    });
    for (addr, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(addr, move |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(delta);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
    }
    World {
        em,
        ctx,
        dst,
        arr,
        slot,
        out,
        pos,
        vel,
        obj,
        kind,
    }
}

#[test]
fn construct() {
    Diff::new(entry!(0x00c6_1b10, array_emitter::construct(Ptr) -> Ptr))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, .. } = world;
            vec![em]
        })
        .run()
        .assert_same();
}

#[test]
fn compute_volume_initial_position_and_velocity() {
    Diff::new(entry!(
        0x00c6_1ba0,
        array_emitter::compute_volume_initial_position_and_velocity(Ptr, u32, u32, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, pos, vel, .. } = world;
        vec![em, 0, pos, vel]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone() {
    Diff::new(entry!(0x00c6_1bc0, array_emitter::create_clone(Ptr, u32) -> Ptr))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_members() {
    Diff::new(entry!(
        0x00c6_1c50,
        array_emitter::copy_members(Ptr, Ptr, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, dst, ctx, .. } = world;
        vec![em, dst, ctx]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone() {
    Diff::new(entry!(0x00c6_1cc0, array_emitter::process_clone(Ptr, u32)))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00c6_1e70, array_emitter::create() -> Ptr))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { .. } = world;
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn load_binary() {
    Diff::new(entry!(0x00c6_1ef0, array_emitter::load_binary(Ptr, Ptr)))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}

#[test]
fn post_link_object() {
    Diff::new(entry!(
        0x00c6_1f30,
        array_emitter::post_link_object(Ptr, Ptr)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, ctx, .. } = world;
        vec![em, ctx]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings() {
    Diff::new(entry!(
        0x00c6_1fc0,
        array_emitter::get_viewer_strings(Ptr, Ptr)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, ctx, .. } = world;
        vec![em, ctx]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_string() {
    Diff::new(entry!(0x00c6_2090, array_emitter::get_viewer_string(Ptr, u32, u32) -> u32))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, kind, .. } = world;
            vec![em, ctx, kind]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_array() {
    Diff::new(entry!(0x00c6_2140, array_emitter::setup_array(Ptr)))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, .. } = world;
            vec![em]
        })
        .run()
        .assert_same();
}

#[test]
fn set_object_pointers() {
    Diff::new(entry!(
        0x00c6_2200,
        array_emitter::set_object_pointers(Ptr, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, obj, .. } = world;
        vec![em, obj]
    })
    .run()
    .assert_same();
}

#[test]
fn get_a_point() {
    Diff::new(entry!(
        0x00c6_2390,
        array_emitter::get_a_point(Ptr, u32, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, pos, vel, .. } = world;
        vec![em, pos, vel]
    })
    .run()
    .assert_same();
}

#[test]
fn object_point() {
    Diff::new(entry!(
        0x00c6_2470,
        array_emitter::object_point(Ptr, u32, u32, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World {
            em, obj, pos, vel, ..
        } = world;
        vec![em, obj, pos, vel]
    })
    .run()
    .assert_same();
}

#[test]
fn vertex_point() {
    Diff::new(entry!(
        0x00c6_25f0,
        array_emitter::vertex_point(Ptr, u32, u32, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World {
            em, obj, pos, vel, ..
        } = world;
        vec![em, obj, pos, vel]
    })
    .run()
    .assert_same();
}

#[test]
fn set_emitter_obj() {
    Diff::new(entry!(
        0x00c6_27e0,
        array_emitter::set_emitter_obj(Ptr, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { em, obj, .. } = world;
        vec![em, obj]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(0x00c6_2800, array_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, kind, .. } = world;
            vec![em, kind]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_array() {
    Diff::new(entry!(
        0x00c6_2890,
        array_emitter::destroy_array(Ptr<NiTArray>)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, .. } = world;
        vec![arr]
    })
    .run()
    .assert_same();
}

#[test]
fn resize_objects() {
    Diff::new(entry!(
        0x00c6_28c0,
        array_emitter::resize_objects(Ptr<NiTArray>, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, kind, .. } = world;
        vec![arr, kind]
    })
    .run()
    .assert_same();
}

#[test]
fn set_at() {
    Diff::new(entry!(
        0x00c6_2b90,
        array_emitter::set_at(Ptr<NiTArray>, u32, u32)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World {
            arr, kind, slot, ..
        } = world;
        vec![arr, kind, slot]
    })
    .run()
    .assert_same();
}

#[test]
fn append() {
    Diff::new(entry!(
        0x00c6_2cc0,
        array_emitter::append(Ptr<NiTArray>, u32) -> u32
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, slot, .. } = world;
        vec![arr, slot]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_at() {
    Diff::new(entry!(
        0x00c6_2d10,
        array_emitter::remove_at(Ptr<NiTArray>, u32, u32) -> u32
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, out, kind, .. } = world;
        vec![arr, out, kind]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_t_array_remove_all() {
    Diff::new(entry!(
        0x00c6_2f40,
        array_emitter::ni_t_array_remove_all(Ptr<NiTArray>)
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, .. } = world;
        vec![arr]
    })
    .run()
    .assert_same();
}

#[test]
fn compact() {
    Diff::new(entry!(0x00c6_3030, array_emitter::compact(Ptr<NiTArray>)))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { arr, .. } = world;
            vec![arr]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_t_primitive_array_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00c6_3210,
        array_emitter::ni_t_primitive_array_scalar_deleting_destructor(
            Ptr<NiTArray>,
            u32,
        ) -> Ptr<NiTArray>
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, kind, .. } = world;
        vec![arr, kind]
    })
    .run()
    .assert_same();
}

#[test]
fn init_array() {
    Diff::new(entry!(
        0x00c6_3260,
        array_emitter::init_array(Ptr<NiTArray>, u16, u16) -> Ptr<NiTArray>
    ))
    .family_with_doubles(&PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let world = setup(e, c);
        let World { arr, kind, .. } = world;
        vec![arr, kind, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn delete_extra() {
    Diff::new(entry!(0x00c6_32f0, array_emitter::delete_extra(Ptr, u32) -> Ptr))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, kind, .. } = world;
            vec![em, kind]
        })
        .run()
        .assert_same();
}

#[test]
fn extra_rtti() {
    Diff::new(entry!(0x00c6_32e0, array_emitter::extra_rtti(Ptr) -> u32))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, .. } = world;
            vec![em]
        })
        .run()
        .assert_same();
}

#[test]
fn emitter_rtti() {
    Diff::new(entry!(0x00c6_3320, array_emitter::emitter_rtti(Ptr) -> u32))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, .. } = world;
            vec![em]
        })
        .run()
        .assert_same();
}

#[test]
fn link_object() {
    Diff::new(entry!(0x00c6_1f10, array_emitter::link_object(Ptr, Ptr)))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}

#[test]
fn register_streamables() {
    Diff::new(entry!(0x00c6_1f60, array_emitter::register_streamables(Ptr, Ptr) -> u8))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}

#[test]
fn save_binary() {
    Diff::new(entry!(0x00c6_1f80, array_emitter::save_binary(Ptr, Ptr)))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}

#[test]
fn is_equal() {
    Diff::new(entry!(0x00c6_1fa0, array_emitter::is_equal(Ptr, Ptr) -> u8))
        .family_with_doubles(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let world = setup(e, c);
            let World { em, ctx, .. } = world;
            vec![em, ctx]
        })
        .run()
        .assert_same();
}
