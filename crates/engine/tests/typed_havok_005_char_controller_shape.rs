//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkCharControllerShape`: `GetAabb`, `GetRTTI`, the Havok-shape size, `Init` and the
//! constructor from a Cinfo, each native version against its translation on the same memory
//! and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, lane);
    }
}

/// An object of `size` bytes with a vtable of 0x200 bytes: every slot holds its own address and
/// `real` slots hold their target.
fn object(e: &mut Engine, size: u32, real: &[(u32, u32)]) -> u32 {
    const VT: u32 = 0x00ff_2000;
    let vt = e.mem.alloc(0x200);
    for slot in (0..0x200u32).step_by(4) {
        e.mem.set_u32(vt + slot, VT + slot);
    }
    for (slot, f) in real {
        e.mem.set_u32(vt + *slot, *f);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// Maps the thread's memory router: the index at `01268108`, the platform TLS getter answering
/// `router` for it.
fn route_memory(e: &mut Engine, router: u32) {
    const ROUTER_INDEX: u32 = 0x0126_8108;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ROUTER_CELL: u32 = 0x0900_0f00;
    e.map(ROUTER_INDEX, 4);
    e.set_global(ROUTER_INDEX, 7u32);
    e.map(ROUTER_CELL, 4);
    e.mem.set_u32(ROUTER_CELL, router);
    e.register_double(TLS_GET_VALUE, |e, a| {
        answer(if a[0] == 7 { e.mem.u32(ROUTER_CELL) } else { 0 })
    });
}

mod char_controller_shape {
    use super::*;
    use engine_typed::havok::char_controller_shape as cs;

    const SCOPE_WORD: u32 = 0x2b4;
    const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const CONVEX_VERTICES_SHAPE_CONSTRUCT: u32 = 0x00d5_9bd0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ALLOC_SLOT: u32 = 0x0900_0004;
    const SET_HK_OBJECT_SLOT: u32 = 0x0900_008c;
    const POST_INIT_SLOT: u32 = 0x0900_00bc;
    const ROUTER_OBJECT: u32 = 0x7100_0000;

    /// The memory router whose allocator (virtual slot 4) hands out zeroed blocks, and the
    /// shape vtable's `SethkObject` (`+0x8c`) and `PostInit` (`+0xbc`).
    fn route_and_double(e: &mut Engine) {
        let allocator = object(e, 0x20, &[(4, ALLOC_SLOT)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        route_memory(e, router);
        e.register_double(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SET_HK_OBJECT_SLOT, nothing);
        e.register(POST_INIT_SLOT, nothing);
        e.register(REMOVE_REFERENCE, nothing);
        e.register(CONVEX_VERTICES_SHAPE_CONSTRUCT, nothing);
        e.register(OBJECT_CONSTRUCT, nothing);
    }

    fn shape(e: &mut Engine) -> u32 {
        object(
            e,
            0x14,
            &[(0x8c, SET_HK_OBJECT_SLOT), (0xbc, POST_INIT_SLOT)],
        )
    }

    fn cinfo(e: &mut Engine) -> u32 {
        let cinfo = e.mem.alloc(0x20);
        e.mem.set_u32(cinfo + 4, 0x3f80_0000);
        e.mem.set_u32(cinfo + 8, 0x6000);
        e.mem.set_u32(cinfo + 0xc, 5);
        e.mem.set_u32(cinfo + 0x14, 0x7000);
        cinfo
    }

    #[test]
    fn fn_00cd7d10_answers_0x70() {
        Diff::new(entry!(
            0x00cd_7d10,
            cs::fn_00cd7d10(Ptr, u32, u32) -> u32
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x14), 1, 2])
        .run()
        .assert_same();
    }

    #[test]
    fn get_aabb_writes_min_then_max() {
        Diff::new(entry!(
            0x00cd_7d20,
            cs::hk_char_controller_shape_get_aabb(Ptr, Ptr, f32, Ptr)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[
            Input::Word,
            Input::Word,
            Input::Of(&[0x3f00_0000u32, 0xffc0_00d4]),
            Input::Word,
        ])
        .setup(|e, c| {
            let this = e.mem.alloc(0x40);
            let other = e.mem.alloc(0x40);
            let out = e.mem.alloc(0x20);
            for lane in 0..4u32 {
                e.mem
                    .set_f32(this + 0x30 + 4 * lane, 10.0 * (lane + 1) as f32);
                e.mem.set_f32(other + 0x30 + 4 * lane, 1.0);
                e.mem.set_f32(this + 0x20 + 4 * lane, lane as f32);
            }
            // The second radius is a NaN: each operation keeps its destination's NaN.
            e.mem.set_u32(this + 0x30, 0x7fc0_00a1);
            e.mem.set_u32(other + 0x30, 0xffc0_00b2);
            e.mem.set_u32(this + 0x20, 0x7fc0_00c3);
            vec![this, other, c.word(2), out]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_r_t_t_i_returns_the_constant() {
        Diff::new(entry!(
            0x00cd_7f20,
            cs::bhk_char_controller_shape_get_r_t_t_i() -> u32
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    }

    #[test]
    fn init_constructs_the_havok_shape_from_the_cinfo() {
        Diff::new(entry!(
            0x00cd_7d60,
            cs::bhk_char_controller_shape_init(
                Ptr<cs::BhkCharControllerShape>,
                Ptr<cs::HkConvexVerticesShapeCinfo>,
            )
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            route_and_double(e);
            let this = shape(e);
            let cinfo = cinfo(e);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_steps_through_the_base_classes_and_initialises() {
        const BASE_COUNT_A: u32 = 0x0126_80f8;
        const BASE_COUNT_B: u32 = 0x0126_8274;
        const BASE_COUNT_C: u32 = 0x0126_8250;
        const CONVEX_VERTICES_COUNT: u32 = 0x0126_869c;
        Diff::new(entry!(
            0x00cd_7e80,
            cs::fn_00cd7e80(
                Ptr<cs::BhkCharControllerShape>,
                Ptr<cs::HkConvexVerticesShapeCinfo>,
            ) -> Ptr
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            route_and_double(e);
            // The constructor's final vtable is the real one: its slots the initialisation
            // calls are doubled.
            let mut table = vec![0u32; 0xc0 / 4];
            table[0x8c / 4] = SET_HK_OBJECT_SLOT;
            table[0xbc / 4] = POST_INIT_SLOT;
            e.put_vtable(0x010c_b4ac, &table);
            for (counter, value) in [
                (BASE_COUNT_A, 1u32),
                (BASE_COUNT_B, 2),
                (BASE_COUNT_C, 3),
                (CONVEX_VERTICES_COUNT, 4),
            ] {
                e.map(counter, 4);
                e.mem.set_u32(counter, value);
            }
            let this = shape(e);
            e.mem.set_u32(this + 0xc, 0xffff_ffff);
            e.mem.set_u32(this + 0x10, 0xffff_ffff);
            let cinfo = cinfo(e);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }
}
