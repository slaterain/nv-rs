//! The differential test of the beam projectile's impact and the geometry tree helpers of the
//! AI family (`engine_typed::ai::run_009ab9c0`) against their translations: the impact, the two
//! forwarders, the geometry scale (particle emitters, locked points and arrays), the fit over a
//! length and the changed mark.
//!
//! The world of each test: the nodes with their vtables, the doubles of the callees (plain
//! answers that write what the code reads back), and the exe's constants mapped.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{run_009ab9c0, AI};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

#[test]
fn beam_impact() {
    const SHOOTER: u32 = 0x004181e0;
    const IMPACT_ALLOWED: u32 = 0x009c2c80;
    const HAS_FLAG: u32 = 0x00444d00;
    const ADD_IMPACT: u32 = 0x009bf5a0;
    const RELEASE_0X88: u32 = 0x00470470;
    const POINT_FROM: u32 = 0x00439ef0;
    const POINT_LENGTH: u32 = 0x00457990;
    const SET_LENGTH: u32 = 0x009795c0;
    Diff::new(entry!(
        0x009a_b9c0,
        run_009ab9c0::beam_impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let allowed = case.word(0) == 0;
        e.register(SHOOTER, |_, _| ret(0x55));
        e.register_double(IMPACT_ALLOWED, move |_, _| ret(u32::from(allowed)));
        e.register(HAS_FLAG, |_, _| ret(0));
        e.register(ADD_IMPACT, |_, _| ret(1));
        e.register(RELEASE_0X88, |_, _| Ret::default());
        e.register(POINT_FROM, |_, a| ret(a[1]));
        e.register(POINT_LENGTH, |_, _| st0(2.5));
        e.register(SET_LENGTH, |_, _| Ret::default());
        let this = e.mem.alloc(0xa0);
        e.put_vtable(0x7000, &vec![0x7100; 0x1f8 / 4]);
        e.mem.set_u32(0x7000 + 0x1f4, 0x71f4);
        e.register(0x71f4, |_, _| ret(0x4444));
        e.mem.set_u32(this, 0x7000);
        e.mem.set_u32(this + 0x98, 1);
        e.mem.set_u8(this + 0x90, 1);
        vec![this, 1, 2, 3, 4, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn forwarders() {
    const FIRST: u32 = 0x009c5870;
    const SECOND: u32 = 0x009c58e0;
    for (addr, callee) in [(0x009a_bef0, FIRST), (0x009a_bf10, SECOND)] {
        let entry = if callee == FIRST {
            entry!(0x009a_bef0, run_009ab9c0::forward_009abef0(Ptr, Ptr))
        } else {
            entry!(0x009a_bf10, run_009ab9c0::forward_009abf10(Ptr, Ptr))
        };
        let _ = addr;
        Diff::new(entry)
            .family(&AI)
            .setup(move |e, _| {
                e.register(callee, |_, _| Ret::default());
                vec![0x1000, 0x2000]
            })
            .run()
            .assert_same();
    }
}

/// The doubles of [`scale_geometry`]: local transform at `+0x40` (its scale at `+0x4c`), data
/// at `+0x80`, the kind tests from a class word at `+0x84`.
fn scale_doubles(e: &mut Engine) {
    e.register(0x0053_7b10, |_, a| ret(a[0] + 0x40));
    e.register(0x0043_9180, |_, _| Ret::default());
    e.register(0x0054_95f0, |e, a| ret(e.mem.u32(a[0] + 0x80)));
    e.register(0x0043_b300, |e, a| {
        ret(u32::from(e.mem.u32(a[1] + 0x84) == a[0]))
    });
}

fn object(e: &mut Engine, class: u32) -> u32 {
    let p = e.mem.alloc(0x100);
    e.mem.set_u32(p + 0x84, class);
    p
}

#[test]
fn scale_geometry_particle_system() {
    const RTTI_NI_PSYS_DATA: u32 = 0x0120_2558;
    const RTTI_NI_PARTICLE_SYSTEM: u32 = 0x0120_24e0;
    const RTTI_NI_PSYS_CYLINDER_EMITTER: u32 = 0x0120_2508;
    Diff::new(entry!(
        0x009a_ba90,
        run_009ab9c0::scale_geometry(Ptr, u32, f32)
    ))
    .family(&AI)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        scale_doubles(e);
        let factor = case.f32(0);
        let node = object(e, RTTI_NI_PARTICLE_SYSTEM);
        let data = object(e, RTTI_NI_PSYS_DATA);
        e.mem.set_u32(node + 0x80, data);
        e.mem.set_f32(node + 0x4c, 2.0);
        let emitter = object(e, RTTI_NI_PSYS_CYLINDER_EMITTER);
        let other = object(e, 0);
        e.mem.set_u32(node + 0x90, emitter);
        e.mem.set_u32(node + 0x94, other);
        e.register(0x004d_7d50, |_, _| ret(2));
        e.register(0x004d_7d70, |e, a| ret(e.mem.u32(a[0] + 0x90 + 4 * a[1])));
        e.register(0x0063_9b20, |_, _| st0(4.0));
        e.register(0x004e_e4b0, |_, _| Ret::default());
        // The factor's bit pattern, to keep the fixture's behaviour with a swept float.
        let _ = factor;
        vec![0, node, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn scale_geometry_locked_points() {
    const RTTI_NI_GEOMETRY: u32 = 0x011f_4acc;
    const ZERO_POINT: u32 = 0x011f_426c;
    Diff::new(entry!(
        0x009a_ba90,
        run_009ab9c0::scale_geometry(Ptr, u32, f32)
    ))
    .family(&AI)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        scale_doubles(e);
        let node = object(e, RTTI_NI_GEOMETRY);
        let data = object(e, 0);
        e.mem.set_u32(node + 0x80, data);
        e.put_vtable(0x7000, &vec![0x7100; 0x90 / 4]);
        e.mem.set_u32(0x7000 + 0x8c, 0x718c);
        e.register(0x718c, |_, _| ret(1));
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, 0x7000);
        e.mem.set_u32(data + 0x88, owner);
        e.register(0x004a_8a90, |e, a| ret(e.mem.u32(a[0] + 0x88)));
        e.register(0x0053_4550, |_, _| Ret::default());
        e.register(0x00a6_7360, |_, _| ret(1));
        e.register(0x00a6_7410, |_, _| Ret::default());
        e.register(0x00a6_73d0, |_, _| Ret::default());
        e.register(0x0047_d370, |_, _| ret(0x1_0002));
        e.map(ZERO_POINT & !0xfff, 0x1000);
        e.register(0x0053_4570, |e, a| {
            e.mem.set_f32(a[2], a[1] as f32);
            e.mem.set_f32(a[2] + 4, 2.0 + a[1] as f32);
            Ret::default()
        });
        e.map(0x7e00, 0x100);
        e.register(0x0065_b390, |e, a| {
            let y = e.mem.u32(a[2] + 4);
            e.mem.set_u32(0x7e00 + 4 * a[1], y);
            Ret::default()
        });
        let _ = case;
        vec![0, node, 0.5f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn scale_geometry_arrays() {
    const RTTI_NI_GEOMETRY: u32 = 0x011f_4acc;
    Diff::new(entry!(
        0x009a_ba90,
        run_009ab9c0::scale_geometry(Ptr, u32, f32)
    ))
    .family(&AI)
    .goes_by_address(&[0x007a_f430])
    .inputs(&[Input::F32])
    .setup(|e, _| {
        scale_doubles(e);
        let node = object(e, RTTI_NI_GEOMETRY);
        let data = object(e, 0);
        e.mem.set_u32(node + 0x80, data);
        e.register(0x004a_8a90, |_, _| ret(0));
        let first = e.mem.alloc(0x18);
        let second = e.mem.alloc(0x10);
        e.mem.set_f32(first + 4, 1.0);
        e.mem.set_f32(first + 0x10, 2.0);
        e.mem.set_f32(second + 4, 3.0);
        e.mem.set_f32(second + 0xc, 4.0);
        e.mem.set_u32(data + 0x90, first);
        e.mem.set_u32(data + 0x94, second);
        e.register(0x007a_f430, |e, a| ret(e.mem.u32(a[0] + 0x90)));
        e.register(0x0055_b980, |e, a| ret(e.mem.u32(a[0] + 0x94)));
        e.register(0x004a_8ae0, |_, _| ret(2));
        e.register(0x0043_c4b0, |_, _| ret(0x31));
        e.put_vtable(0x7300, &vec![0x7400; 0xdc / 4]);
        e.mem.set_u32(0x7300 + 0xd8, 0x74d8);
        e.register(0x74d8, |_, _| Ret::default());
        e.mem.set_u32(node, 0x7300);
        vec![0, node, 0x4000_0000]
    })
    .run()
    .assert_same();
}

/// The tree doubles: kinds from +0x84, children from slot +0xc (the list at +0x88), the
/// local translation at +0x58, the geometry's size answer.
fn tree_doubles(e: &mut Engine) {
    scale_doubles(e);
    e.map(0x0101_2060 & !0xfff, 0x1000);
    e.mem.set_u64(0x0101_2060, 0);
    e.put_vtable(0x7000, &[0, 0, 0, 0x700c]);
    e.register(0x700c, |e, a| ret(e.mem.u32(a[0] + 0x88)));
    e.register(0x0043_b480, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register(0x0043_c490, |_, a| ret(a[0] + 0x58));
    e.register(0x0044_0460, |_, _| Ret::default());
    e.register(0x0097_9840, |_, _| st0(4.0));
    e.register(0x00a6_7050, |_, _| Ret::default());
}

/// A node with the vtable whose slot `+0xc` gives the children list at `+0x88`.
fn parent(e: &mut Engine, children: &[u32]) -> u32 {
    let node = object(e, 0);
    e.mem.set_u32(node, 0x7000);
    let list = e.mem.alloc(4 + 4 * children.len() as u32);
    e.mem.set_u32(list, children.len() as u32);
    for (i, c) in children.iter().enumerate() {
        e.mem.set_u32(list + 4 + 4 * i as u32, *c);
    }
    e.mem.set_u32(node + 0x88, list);
    node
}

#[test]
fn fit_tree() {
    const RTTI_NI_GEOMETRY: u32 = 0x011f_4acc;
    Diff::new(entry!(
        0x009a_bd00,
        run_009ab9c0::fit_tree(Ptr, u32, f32, f32)
    ))
    .family(&AI)
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        tree_doubles(e);
        let geometry = object(e, RTTI_NI_GEOMETRY);
        let root = parent(e, &[geometry]);
        vec![0x9000, root, case.f32(0).to_bits(), case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn mark_changed() {
    const RTTI_NI_GEOMETRY: u32 = 0x011f_4acc;
    Diff::new(entry!(0x009a_be40, run_009ab9c0::mark_changed(Ptr, u32)))
        .family(&AI)
        .setup(|e, _| {
            tree_doubles(e);
            let geometry = object(e, RTTI_NI_GEOMETRY);
            let data = object(e, 0);
            e.mem.set_u32(geometry + 0x80, data);
            let bare = object(e, RTTI_NI_GEOMETRY);
            let inner = parent(e, &[geometry, bare]);
            let root = parent(e, &[inner]);
            vec![0, root]
        })
        .run()
        .assert_same();
}
