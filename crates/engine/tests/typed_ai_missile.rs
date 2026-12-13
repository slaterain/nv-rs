//! The differential test of the Havok constraint info classes and the missile projectile of the
//! AI family (`engine_typed::ai::run_009ba550`) against their translations: the cinfo
//! constructors, destructors and scalar deleting destructors; the missile's save, load,
//! init-load, finish-load and revert slots, its predicate, the impact dispatch, the muzzle
//! flash constructor and the impact handling.
//!
//! The world of each test: the objects of the classes with their vtables, the doubles of the
//! callees (plain answers that write what the code reads back), and the exe's globals mapped.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::run_009ba550::{HkConstraintCinfo, MissileProjectile, MuzzleFlash};
use engine_typed::ai::{run_009ba550, AI};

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

fn stub(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

fn cinfo(e: &mut Engine) -> Ptr<HkConstraintCinfo> {
    let cinfo = e.new_object::<HkConstraintCinfo>();
    e.set(cinfo, HkConstraintCinfo::vfptr, 0xdead_0001);
    e.set(cinfo, HkConstraintCinfo::pData, Ptr::new(0xdead_0002));
    e.set(cinfo, HkConstraintCinfo::ePriority, 0xdead_0003);
    e.set(cinfo, HkConstraintCinfo::pEntityA, Ptr::new(0xdead_0004));
    e.set(cinfo, HkConstraintCinfo::pEntityB, Ptr::new(0xdead_0005));
    cinfo
}

#[test]
fn constraint_cinfo_construct() {
    Diff::new(entry!(
        0x009b_a570,
        run_009ba550::hk_constraint_cinfo_construct(
            Ptr<HkConstraintCinfo>,
        ) -> Ptr<HkConstraintCinfo>
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .setup(|e, _| vec![cinfo(e).addr()])
    .run()
    .assert_same();
}

#[test]
fn hinge_constraint_cinfo_construct() {
    Diff::new(entry!(
        0x009b_a550,
        run_009ba550::hk_hinge_constraint_cinfo_construct(
            Ptr<HkConstraintCinfo>,
        ) -> Ptr<HkConstraintCinfo>
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .setup(|e, _| vec![cinfo(e).addr()])
    .run()
    .assert_same();
}

#[test]
fn constraint_cinfo_destruct() {
    const CONSTRAINT_SET_DATA: u32 = 0x00c8_9ac0;
    Diff::new(entry!(
        0x009b_a5f0,
        run_009ba550::hk_constraint_cinfo_destruct(Ptr<HkConstraintCinfo>)
    ))
    .family(&AI)
    .setup(|e, _| {
        e.register(CONSTRAINT_SET_DATA, |_, _| Ret::default());
        vec![cinfo(e).addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn hinge_constraint_cinfo_destruct() {
    const CONSTRAINT_SET_DATA: u32 = 0x00c8_9ac0;
    Diff::new(entry!(
        0x009b_a610,
        run_009ba550::hk_hinge_constraint_cinfo_destruct(Ptr<HkConstraintCinfo>)
    ))
    .family(&AI)
    .setup(|e, _| {
        e.register(CONSTRAINT_SET_DATA, |_, _| Ret::default());
        vec![cinfo(e).addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn constraint_cinfo_scalar_deleting_destructor() {
    const CONSTRAINT_SET_DATA: u32 = 0x00c8_9ac0;
    const FREE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009b_a5c0,
        run_009ba550::hk_constraint_cinfo_scalar_deleting_destructor(
            Ptr<HkConstraintCinfo>,
            u32,
        )
            -> Ptr<HkConstraintCinfo>
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stub(e, &[CONSTRAINT_SET_DATA, FREE]);
        vec![cinfo(e).addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hinge_constraint_cinfo_scalar_deleting_destructor() {
    const CONSTRAINT_SET_DATA: u32 = 0x00c8_9ac0;
    const FREE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009b_a630,
        run_009ba550::hk_hinge_constraint_cinfo_scalar_deleting_destructor(
            Ptr<HkConstraintCinfo>,
            u32,
        ) -> Ptr<
            HkConstraintCinfo,
        >
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stub(e, &[CONSTRAINT_SET_DATA, FREE]);
        vec![cinfo(e).addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn missile_save() {
    Diff::new(entry!(
        0x009b_aaa0,
        run_009ba550::missile_projectile_save_game(Ptr<MissileProjectile>, Ptr)
    ))
    .family_with_doubles(&AI)
    .setup(|e, _| {
        stub(e, &[0x009c_4ff0, 0x0086_5e50]);
        vec![e.new_object::<MissileProjectile>().addr(), 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn missile_load() {
    Diff::new(entry!(
        0x009b_aad0,
        run_009ba550::missile_projectile_load_game(Ptr<MissileProjectile>, Ptr)
    ))
    .family_with_doubles(&AI)
    .setup(|e, _| {
        stub(e, &[0x009c_52f0, 0x0086_4980]);
        vec![e.new_object::<MissileProjectile>().addr(), 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn missile_init_load_game() {
    const BASE: u32 = 0x009c_5740;
    Diff::new(entry!(
        0x009b_ab00,
        run_009ba550::missile_projectile_init_load_game(Ptr<MissileProjectile>, u32)
    ))
    .family_with_doubles(&AI)
    .setup(|e, _| {
        e.register(BASE, |_, _| Ret::default());
        vec![e.new_object::<MissileProjectile>().addr(), 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn missile_finish_load_game() {
    const BASE: u32 = 0x009c_5870;
    Diff::new(entry!(
        0x009b_ab20,
        run_009ba550::missile_projectile_finish_load_game(Ptr<MissileProjectile>, u32)
    ))
    .family_with_doubles(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(BASE, |_, _| Ret::default());
        let this = e.new_object::<MissileProjectile>();
        let table = e.mem.alloc(0x200);
        e.mem.set_u32(table + 0x1d0, 0x7200);
        e.mem.set_u32(this.addr(), table);
        let answers = case.word(0) != 0;
        e.register_double(0x7200, move |_, _| ret(if answers { 0x1234 } else { 0 }));
        vec![this.addr(), 0x55]
    })
    .run()
    .assert_same();
}

#[test]
fn missile_revert() {
    const BASE: u32 = 0x009c_58e0;
    Diff::new(entry!(
        0x009b_ab70,
        run_009ba550::missile_projectile_revert(Ptr<MissileProjectile>, u32)
    ))
    .family_with_doubles(&AI)
    .setup(|e, _| {
        e.register(BASE, |_, _| Ret::default());
        let this = e.new_object::<MissileProjectile>();
        e.set(this, MissileProjectile::eImpactResult, 4);
        vec![this.addr(), 0x66]
    })
    .run()
    .assert_same();
}

#[test]
fn missile_predicate() {
    const TEST: u32 = 0x0097_8f10;
    Diff::new(entry!(
        0x009b_aba0,
        run_009ba550::missile_predicate(Ptr<MissileProjectile>) -> bool
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 3, 4])])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(TEST, move |_, _| ret(if answer == 3 { 1 } else { 0 }));
        let this = e.new_object::<MissileProjectile>();
        e.set(this, MissileProjectile::eImpactResult, answer);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

/// A projectile whose slot +0x1D0 is `OBJECT_GETTER` (answering `object`) and whose slot
/// +0x2A4 is `MOVE_SLOT`.
fn projectile(e: &mut Engine, object: u32) -> Ptr<MissileProjectile> {
    let vtable = e.mem.alloc(0x500);
    e.mem.set_u32(vtable + 0x1d0, 0x0710_0000);
    e.mem.set_u32(vtable + 0x2a4, 0x0710_0010);
    e.register(0x0710_0000, |_, _| ret(0));
    e.register(0x0710_0010, |_, _| Ret::default());
    let this = e.new_object::<MissileProjectile>();
    e.mem.set_u32(this.addr(), vtable);
    let _ = object;
    this
}

#[test]
fn impact_dispatch() {
    const LIST_NEXT: u32 = 0x0072_6070;
    const LIST_IS_EMPTY: u32 = 0x0082_56d0;
    const NODE_ITEM: u32 = 0x0068_15c0;
    const CUT: u32 = 0x009b_90b0;
    Diff::new(entry!(
        0x009b_abe0,
        run_009ba550::impact_dispatch(Ptr<MissileProjectile>)
    ))
    .goes_by_address(&[
        LIST_NEXT,
        LIST_IS_EMPTY,
        NODE_ITEM,
        0x009b_a660,
        0x009b_90b0,
    ])
    .inputs(&[Input::Of(&[0, 1, 3, 4])])
    .setup(|e, case| {
        let state = case.word(0);
        let collidee_true = state != 1;
        // State 4 reaches the real impact handling; it finds no 3D object and stops.
        e.map(0x011f_2024, 8);
        e.map(0x011f_2020, 8);
        e.map(0x0101_7b78, 8);
        e.map(0x011d_df38, 8);
        e.register(0x0042_ce10, |_, _| Ret::default());
        let stick_source = e.mem.alloc(4);
        e.mem.set_f32(stick_source, 1.0);
        e.register_double(0x0040_3e20, move |_, _| ret(stick_source));
        e.register(LIST_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(LIST_IS_EMPTY, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
        });
        e.register(NODE_ITEM, |_, a| ret(a[0]));
        e.register(CUT, |_, _| Ret::default());
        e.register(0x009b_a660, |_, _| Ret::default());
        let this = projectile(e, 0);
        let collidee = e.mem.alloc(0x120);
        let table = e.mem.alloc(0x110);
        e.mem.set_u32(collidee, table);
        e.mem
            .set_u32(table + 0x100, if collidee_true { 0x0710_0020 } else { 0 });
        e.register(0x0710_0020, |_, _| ret(1));
        let impact = e.mem.alloc(8);
        e.mem.set_u32(impact, collidee);
        e.mem.set_u32(this.addr() + 0x88, impact);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, impact);
        e.mem.set_u32(this.addr() + 0x8c, second);
        e.set(this, MissileProjectile::eImpactResult, state);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn muzzle_flash_construct() {
    const SOURCE_OBJECT: u32 = 0x0041_81e0;
    const WEAPON: u32 = 0x0047_6c90;
    const DURATION: u32 = 0x0050_7e10;
    const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
    const NI_POINTER_SET: u32 = 0x0066_b0d0;
    Diff::new(entry!(
        0x009b_acb0,
        run_009ba550::muzzle_flash_construct(Ptr<MuzzleFlash>, u32, u32) -> Ptr<MuzzleFlash>
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let source = 0;
        e.register(SOURCE_OBJECT, |_, a| ret(a[0] + 1));
        e.register(WEAPON, |_, a| ret(a[0] + 2));
        e.register(DURATION, |_, _| st0(0.25));
        e.register(NI_POINTER_CONSTRUCT, |_, _| Ret::default());
        e.register(NI_POINTER_SET, |_, _| Ret::default());
        let flash = e.new_object::<MuzzleFlash>();
        vec![flash.addr(), source, 0x600]
    })
    .run()
    .assert_same();
}

#[test]
fn impact_handling() {
    const FREE: u32 = 0x0040_1030;
    const SELF_GETTER: u32 = 0x0068_15c0;
    const NI_POINTER_SET: u32 = 0x0066_b0d0;
    const LIST_NEXT: u32 = 0x0072_6070;
    const LIST_IS_EMPTY: u32 = 0x0082_56d0;
    const HOLDER_GET: u32 = 0x007a_f430;
    const IMPACT_HANDLING_QUERY: u32 = 0x0042_ce10;
    #[allow(dead_code)]
    const REFERENCE_HOLDER: u32 = 0x011f_2250;
    const STICK_VALUE: u32 = 0x011f_2020;
    #[allow(dead_code)]
    const STICK_VALUE_GUARD: u32 = 0x011f_2024;
    const STICK_TIME: u32 = 0x0101_7b78;
    const IMPACT_QUERY_OBJECT: u32 = 0x011d_df38;
    #[allow(dead_code)]
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const STICK_ACCESSOR: u32 = 0x0040_3e20;
    #[allow(dead_code)]
    const STICK_SOURCE: u32 = 0x011c_fc8c;
    Diff::new(entry!(
        0x009b_a660,
        run_009ba550::impact_handling(Ptr<MissileProjectile>)
    ))
    .goes_by_address(&[
        LIST_IS_EMPTY,
        HOLDER_GET,
        SELF_GETTER,
        0x009b_7cb0,
        0x009b_8c90,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let missing_target = case.word(0) == 1;
        let motion = if case.word(0) == 2 { 4 } else { 5 };
        e.map(STICK_VALUE, 8);
        e.map(STICK_TIME, 8);
        e.map(IMPACT_QUERY_OBJECT, 8);
        e.mem.set_f32(STICK_TIME, 10.0);
        let cell = e.mem.alloc(4);
        e.mem.set_f32(cell, 3.5);
        e.register_double(STICK_ACCESSOR, move |_, _| ret(cell));
        e.register_double(IMPACT_HANDLING_QUERY, |_, _| ret(0));
        e.register_double(HOLDER_GET, |_, _| ret(0));
        e.register_double(SELF_GETTER, |_, a| ret(a[0]));
        e.register_double(LIST_IS_EMPTY, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
        });
        e.register_double(LIST_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(FREE, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
        e.register(NI_POINTER_SET, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0046_0140, |_, a| ret(a[0] + 0x10));
        e.register_double(0x004b_5820, |_, _| ret(0xa0));
        e.register_double(0x004b_5a80, move |_, _| {
            ret(if missing_target { 0 } else { 0xb0 })
        });
        e.register(0x0043_b4d0, |_, _| ret(1));
        e.register(0x004b_5260, |_, _| ret(0xd0));
        e.register(0x006f_a820, |_, _| ret(0xe0));
        e.register(0x009b_7010, |_, _| ret(0x11));
        e.register(0x0045_bb20, |_, _| ret(0x22));
        e.register(0x0043_9e90, |_, _| ret(0x33));
        e.register(0x009b_8c90, |_, _| Ret::default());
        e.register_double(0x0051_7630, move |_, _| ret(motion));
        e.register_double(0x0046_1130, |_, a| ret(0x1000 + a[0]));
        e.register(0x009b_7cb0, |_, _| ret(0x66));
        let transform = e.mem.alloc(0x34);
        e.register_double(0x0062_c250, move |_, _| ret(transform));
        for addr in [
            0x0043_b4f0,
            0x0047_6a80,
            0x004b_4880,
            0x004a_39f0,
            0x0062_6cb0,
            0x00c6_9f50,
            0x0043_d410,
            0x00a5_9c60,
            0x00c6_a350,
            0x0044_4d00,
            0x0046_10f0,
            0x005a_e3d0,
            0x0062_8f30,
            0x005d_e0a0,
            0x0057_5830,
            0x009b_f470,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0046_10f0, |_, _| ret(0x44));
        let vtable = e.mem.alloc(0x300);
        e.mem.set_u32(vtable + 0x1d0, 0x0710_0000);
        e.mem.set_u32(vtable + 0x2a4, 0x0710_0010);
        e.mem.set_u32(vtable + 0x9c, 0x0710_0020);
        let object_3d = e.mem.alloc(0x40);
        e.mem.set_u32(object_3d, vtable);
        e.register_double(0x0710_0000, move |_, _| ret(object_3d));
        e.register(0x0710_0010, |_, _| Ret::default());
        e.register(0x0710_0020, |_, _| ret(0x9999));
        let this = e.new_object::<MissileProjectile>();
        e.mem.set_u32(this.addr(), vtable);
        let collidee = e.mem.alloc(0x120);
        let collidee_table = e.mem.alloc(0x110);
        e.mem.set_u32(collidee, collidee_table);
        e.mem.set_u32(collidee_table + 0x100, 0x0710_0030);
        e.register(0x0710_0030, |_, _| Ret::default());
        let impact = e.mem.alloc(0x30);
        e.mem.set_u32(impact, collidee);
        e.mem.set_u32(impact + 0x1c, 0x5000);
        e.mem.set_u32(this.addr() + 0x88, impact);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}
