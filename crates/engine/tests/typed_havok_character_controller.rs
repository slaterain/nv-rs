//! The differential tests of the havok-003 functions (the `engine_typed::havok` family): the
//! character controller's state and modifiers, the character proxy, the closest-point collector
//! and the caching shape phantom's inlined constructors, each native version against its
//! translation on the same memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words. The havok family is named so its members (which the functions
//! under test reach through `typed_call!`) run natively on the direct run, and by address on the
//! run before it.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};

const MAX_CALLS: usize = 2_000;

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// What every test adds: the family, the call budget.
trait Hk {
    fn hk(self) -> Diff;
}

impl Hk for Diff {
    fn hk(self) -> Diff {
        self.family_with_doubles(&engine_typed::havok::HAVOK)
            .max_calls(MAX_CALLS)
    }
}

mod controller_area {
    use super::*;
    use engine_typed::havok::character_controller as cc;

    type Ctl = Ptr<cc::Ctl>;

    const SIZE: u32 = 0x650;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_SIZED: u32 = 0x00aa_1460;
    const SHAPE_COLLECTION_DESTRUCT: u32 = 0x00cd_2de0;
    const ROUTER_INDEX: u32 = 0x0126_8108;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const FREE_SLOT: u32 = 0x7000_0008;

    /// The thread's memory router: the index at `01268108` and the value the platform TLS
    /// getter answers for it (the router is a family member, so it is not a double).
    fn route_memory(e: &mut Engine, router: u32) {
        e.map(ROUTER_INDEX, 4);
        e.set_global(ROUTER_INDEX, 7u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            answer(if a[0] == 7 { router } else { 0 })
        });
    }

    fn controller(e: &mut Engine) -> u32 {
        e.mem.alloc(SIZE)
    }

    #[test]
    fn update_state_moves_the_wanted_state_and_resets_it() {
        // 0xb: nothing to do; 5: the state moves and the want becomes 0xb.
        Diff::new(entry!(
            0x00c6_cba0,
            cc::bhk_character_controller_update_state(Ctl)
        ))
        .hk()
        .inputs(&[Input::Of(&[0xb, 5])])
        .setup(|e, c| {
            let this = controller(e);
            e.mem.set_u32(this + 0x520, c.word(0));
            e.mem.set_u32(this + 0x3f0, 0x99);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn rotation_modifier_setter_keeps_the_larger() {
        Diff::new(entry!(0x00c6_cbc0, cc::fn_00c6cbc0(Ctl, f32, f32)))
            .hk()
            .inputs(&[Input::Word, Input::F32, Input::F32])
            .setup(|e, c| {
                let this = controller(e);
                e.mem.set_f32(this + 0x528, 2.0);
                e.mem.set_f32(this + 0x52c, 7.0);
                vec![this, c.f32(1).to_bits(), c.f32(2).to_bits()]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn apply_rotation_modifier_decays_it() {
        // 0: fRotModTime 0.5 (positive); 1: 0 (cleared); a negative one is tried too.
        Diff::new(entry!(
            0x00c6_cc10,
            cc::bhk_character_controller_apply_rotation_modifier(Ctl, f32, f32) -> f32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32])
        .setup(|e, c| {
            e.map(0x0103_c7c8, 8);
            e.set_global(0x0103_c7c8, 0.05f64);
            let this = controller(e);
            let remaining = [0.5f32, 0.0, -2.0][c.word(0) as usize];
            e.mem.set_f32(this + 0x52c, remaining);
            e.mem.set_f32(this + 0x528, 0.25);
            vec![this, c.f32(1).to_bits(), c.f32(2).to_bits()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ref_ptr_release_clears_the_pointer() {
        Diff::new(entry!(0x00c6_cca0, cc::fn_00c6cca0(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                e.register(REMOVE_REFERENCE, nothing);
                let cell = e.mem.alloc(4);
                e.mem.set_u32(cell, if c.word(0) == 0 { 0 } else { 0x1234 });
                vec![cell]
            })
            .run()
            .assert_same();
    }

    fn vectors(e: &mut Engine) -> [u32; 3] {
        let out = e.mem.alloc(0x10);
        let a = e.mem.alloc(0x10);
        let b = e.mem.alloc(0x10);
        for (base, value) in [(out, 9.0f32), (a, 2.5), (b, 0.75)] {
            for lane in 0..4u32 {
                e.mem.set_f32(base + 4 * lane, value + lane as f32);
            }
        }
        [out, a, b]
    }

    #[test]
    fn subtract_first_lane() {
        Diff::new(entry!(0x00c6_ccc0, cc::fn_00c6ccc0(Ptr, Ptr, Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0])])
            .setup(|e, _| vectors(e).to_vec())
            .run()
            .assert_same();
    }

    #[test]
    fn add_first_lane_returns_the_output() {
        Diff::new(entry!(0x00c6_cce0, cc::fn_00c6cce0(Ptr, Ptr, Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0])])
            .setup(|e, _| vectors(e).to_vec())
            .run()
            .assert_same();
    }

    fn copied(e: &mut Engine, bytes: u32) -> Vec<u32> {
        let dst = e.mem.alloc(bytes);
        let src = e.mem.alloc(bytes);
        for word in 0..bytes / 4 {
            e.mem.set_u32(src + 4 * word, 0x1000 + word);
        }
        vec![dst, src]
    }

    #[test]
    fn copy_twelve_words() {
        Diff::new(entry!(0x00c6_cd00, cc::fn_00c6cd00(Ptr, Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
            .setup(|e, _| copied(e, 0x30))
            .run()
            .assert_same();
    }

    #[test]
    fn copy_twelve_words_returning_this() {
        Diff::new(entry!(0x00c6_cd30, cc::fn_00c6cd30(Ptr, Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
            .setup(|e, _| copied(e, 0x30))
            .run()
            .assert_same();
    }

    #[test]
    fn copy_sixteen_words_returning_this() {
        Diff::new(entry!(0x00c6_cd60, cc::fn_00c6cd60(Ptr, Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
            .setup(|e, _| copied(e, 0x40))
            .run()
            .assert_same();
    }

    #[test]
    fn shape_collection_rtti() {
        Diff::new(entry!(
            0x00c6_cd90,
            cc::bhk_shape_collection_get_rtti(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x14)])
        .run()
        .assert_same();
    }

    #[test]
    fn shape_collection_deleting_destructor_frees_on_bit_zero() {
        Diff::new(entry!(
            0x00c6_cda0,
            cc::bhk_shape_collection_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.register(SHAPE_COLLECTION_DESTRUCT, nothing);
            e.register(FREE_SIZED, nothing);
            vec![e.mem.alloc(0x14), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cinfo_size_free_goes_through_the_allocator() {
        Diff::new(entry!(0x00c6_cdc0, cc::fn_00c6cdc0(u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let allocator = e.mem.alloc(0x40);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 8, FREE_SLOT);
                e.mem.set_u32(allocator, table);
                route_memory(e, router);
                e.register(FREE_SLOT, nothing);
                let block = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x80) };
                vec![block]
            })
            .run()
            .assert_same();
    }

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const POINT_COLLECTOR_CONSTRUCT: u32 = 0x00cd_3410;
    const COUNT_CHARACTER_PROXY: u32 = 0x0126_8340;
    const UN_MARK_WRITE: u32 = 0x00ca_c110;
    const HKP_CHECK_SUPPORT: u32 = 0x00ca_fd00;
    const INTEGRATE_WITH_COLLECTORS: u32 = 0x00ca_fbd0;
    const POINT_COLLECTOR_HANDLE_COLLISIONS: u32 = 0x00cd_32b0;
    const POINT_COLLECTOR_DESTRUCT: u32 = 0x00cd_3490;
    const CHARACTER_PROXY_DESTRUCT: u32 = 0x00ca_bf50;
    const CACHING_PHANTOM_INIT: u32 = 0x00cc_2530;
    const CACHING_PHANTOM_DESTRUCT: u32 = 0x00cc_2350;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SHAPE_PHANTOM_DESTRUCT: u32 = 0x00c9_eb30;
    const GET_STATE: u32 = 0x00ca_9600;
    const COLLISION_BOX_INIT: u32 = 0x00cb_e9f0;
    const ALLOC_SLOT: u32 = 0x7000_0004;
    const HAVOK_SLOT_8C: u32 = 0x7000_008c;
    const HAVOK_SLOT_BC: u32 = 0x7000_00bc;
    const WORLD_GET: u32 = 0x7000_0094;
    const HAVOK_PHANTOM_CONSTRUCT: u32 = 0x00d4_ce10;
    const COLLECTOR_FAR: u32 = 0x0104_da48;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const FLOAT_TENTH: u32 = 0x0101_e2bc;
    const FLOAT_TWENTIETH: u32 = 0x0101_81bc;
    const FLOAT_TEN: u32 = 0x0101_7b78;
    const FLOAT_HALF_PI: u32 = 0x0101_ff38;

    fn put_vtable_at(e: &mut Engine, address: u32, entries: &[(u32, u32)]) {
        let words = entries
            .iter()
            .map(|(offset, _)| offset / 4 + 1)
            .max()
            .unwrap();
        let mut table = vec![0u32; words as usize];
        for (offset, target) in entries {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(address, &table);
    }

    #[test]
    fn proxy_cinfo_defaults() {
        Diff::new(entry!(0x00c6_cde0, cc::fn_00c6cde0(Ptr)))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                for (address, value) in [
                    (FLOAT_ZERO, 0u32),
                    (FLOAT_ONE, 1.0f32.to_bits()),
                    (FLOAT_TENTH, 0.1f32.to_bits()),
                    (FLOAT_TWENTIETH, 0.05f32.to_bits()),
                    (FLOAT_TEN, 10.0f32.to_bits()),
                    (FLOAT_HALF_PI, std::f32::consts::FRAC_PI_2.to_bits()),
                    (COLLECTOR_FAR, 0x7f7f_ffee),
                ] {
                    e.map(address, 4);
                    e.set_global(address, value);
                }
                let info = e.mem.alloc(0x80);
                for word in 0..0x20 {
                    e.mem.set_u32(info + 4 * word, 0x5555_5555);
                }
                vec![info]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn character_proxy_constructor() {
        Diff::new(entry!(0x00c6_ce80, cc::fn_00c6ce80(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                e.register(POINT_COLLECTOR_CONSTRUCT, nothing);
                e.map(COUNT_CHARACTER_PROXY, 4);
                e.set_global(COUNT_CHARACTER_PROXY, 10u32);
                let this = e.mem.alloc(0x3e0);
                e.mem.set_u32(this + 0xc, 0xffff_ffff);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn proxy_cinfo_size_is_0x80() {
        Diff::new(entry!(
            0x00c6_cee0,
            cc::bhk_character_proxy_q_cinfo_size(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x10)])
        .run()
        .assert_same();
    }

    #[test]
    fn proxy_check_support_needs_both() {
        Diff::new(entry!(
            0x00c6_cef0,
            cc::bhk_character_proxy_check_support(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x10]), Input::Of(&[0x20])])
        .setup(|e, c| {
            e.register(HKP_CHECK_SUPPORT, nothing);
            if c.word(0) == 0 {
                return vec![0, c.word(1), c.word(2)];
            }
            let this = e.mem.alloc(0x20);
            put_vtable_at(e, 0x7002_1000, &[(0x98, UN_MARK_SLOT)]);
            e.register(UN_MARK_SLOT, nothing);
            e.mem.set_u32(this, 0x7002_1000);
            if c.word(0) == 2 {
                e.mem.set_u32(this + 8, 0x1234);
            }
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn proxy_integrate_builds_the_stack_collector() {
        Diff::new(entry!(
            0x00c6_cf30,
            cc::bhk_character_proxy_integrate(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x30])])
        .setup(|e, c| {
            for call in [
                POINT_COLLECTOR_CONSTRUCT,
                INTEGRATE_WITH_COLLECTORS,
                POINT_COLLECTOR_HANDLE_COLLISIONS,
                POINT_COLLECTOR_DESTRUCT,
            ] {
                e.register(call, nothing);
            }
            let this = e.mem.alloc(0x40);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 8, 0x1234);
            }
            put_vtable_at(e, 0x7002_0000, &[(0x94, WORLD_GET), (0x98, UN_MARK_SLOT)]);
            e.register(UN_MARK_SLOT, nothing);
            e.mem.set_u32(this, 0x7002_0000);
            e.register(WORLD_GET, |_, _| answer(0x5000));
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn proxy_deleting_destructor() {
        Diff::new(entry!(
            0x00c6_d010,
            cc::bhk_character_proxy_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.register(CHARACTER_PROXY_DESTRUCT, nothing);
            e.register(FREE_SIZED, nothing);
            vec![e.mem.alloc(0x3e0), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn caching_phantom_constructor() {
        Diff::new(entry!(
            0x00c6_d040,
            cc::bhk_caching_shape_phantom_construct(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Of(&[0x3000])])
        .setup(|e, c| {
            for counter in [0x0126_810c, 0x0126_8238, 0x0126_8208, 0x0126_85a0] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
            e.register(REF_OBJECT_CONSTRUCT, nothing);
            // What the caching phantom's Init reaches: the allocator, the phantom's
            // construction, its two virtual slots and the reference drop.
            put_vtable_at(e, 0x7001_1000, &[(4, ALLOC_SLOT)]);
            let allocator = e.mem.alloc(0x40);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, 0x7001_1000);
            route_memory(e, router);
            e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(HAVOK_PHANTOM_CONSTRUCT, |e, a| {
                let bytes = e.mem.bytes(a[2], 0x40);
                e.mem.write(a[0] + 0x10, &bytes);
                answer(a[0])
            });
            e.register(REMOVE_REFERENCE, nothing);
            e.register(HAVOK_SLOT_8C, nothing);
            e.register(HAVOK_SLOT_BC, nothing);
            put_vtable_at(
                e,
                0x010c_4694,
                &[(0x8c, HAVOK_SLOT_8C), (0xbc, HAVOK_SLOT_BC)],
            );
            let this = e.mem.alloc(0x18);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(cinfo, 0x1111);
            e.mem.set_u32(cinfo + 4, 0x2222);
            let _ = c;
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn caching_phantom_rtti_and_size() {
        Diff::new(entry!(
            0x00c6_d0e0,
            cc::bhk_caching_shape_phantom_get_rtti(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x18)])
        .run()
        .assert_same();
        Diff::new(entry!(0x00c6_d0f0, cc::fn_00c6d0f0(Ptr) -> u32))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| vec![e.mem.alloc(0x18)])
            .run()
            .assert_same();
    }

    #[test]
    fn caching_phantom_deleting_destructor() {
        Diff::new(entry!(
            0x00c6_d100,
            cc::bhk_caching_shape_phantom_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            for counter in [0x0126_810c, 0x0126_8238, 0x0126_8208, 0x0126_85a0] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SHAPE_PHANTOM_DESTRUCT, nothing);
            e.register(FREE_SIZED, nothing);
            vec![e.mem.alloc(0x18), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn context_state_4_to_6() {
        Diff::new(entry!(0x00c6_d120, cc::fn_00c6d120(Ctl) -> bool))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let this = controller(e);
                let state = [4u32, 7, 5, 6][c.word(0) as usize];
                e.mem.set_u32(this + 0x3e0 + 0x10, state);
                e.register(GET_STATE, |e, a| answer(e.mem.u32(a[0] + 0x10)));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn push_delta_clears_only_when_counted() {
        Diff::new(entry!(0x00c6_d150, cc::fn_00c6d150(Ctl)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let this = controller(e);
                e.mem.set_u32(this + 0x590, c.word(0));
                for word in 0..4 {
                    e.mem.set_u32(this + 0x580 + 4 * word, 0x1111 + word);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn closest_collector_reset() {
        Diff::new(entry!(
            0x00c6_d170,
            cc::hkp_closest_cd_point_collector_reset(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COLLECTOR_FAR, 4);
            e.set_global(COLLECTOR_FAR, 0x7f7f_ffeeu32);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x30, 0x1111);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn simple_shape_phantom_constructor() {
        Diff::new(entry!(0x00c6_d190, cc::fn_00c6d190(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                for counter in [0x0126_810c, 0x0126_8238, 0x0126_8208, 0x0126_822c] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                vec![e.mem.alloc(0x18)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn collision_box_constructor() {
        Diff::new(entry!(
            0x00c6_d1e0,
            cc::fn_00c6d1e0(Ptr, u32, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, _| {
            for counter in [0x0126_810c, 0x0126_8238, 0x0126_8208, 0x0126_822c] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
            e.register(REF_OBJECT_CONSTRUCT, nothing);
            e.register(COLLISION_BOX_INIT, nothing);
            vec![e.mem.alloc(0x18), 0x1234, 0x5678]
        })
        .run()
        .assert_same();
    }

    const COLLISION_BOX_DESTRUCT: u32 = 0x00cb_e880;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const LIST_SHAPE_INIT: u32 = 0x00c8_b090;
    const LIST_SHAPE_DESTRUCT: u32 = 0x00c8_adf0;
    const STATIC_REFERENCED_OBJECT: u32 = 0x0126_7bb8;
    const STATIC_NI_POINTER: u32 = 0x0126_7be0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const SCOPE_WORD: u32 = 0x2b4;
    const HKP_GET_POSITION: u32 = 0x00ca_c910;
    const WORLD_REMOVE_PHANTOM: u32 = 0x00c9_2c70;
    const WORLD_ADD_PHANTOM: u32 = 0x00c9_36a0;
    const UN_MARK_SLOT: u32 = 0x7002_0098;
    const COLLISION_BOX_UPDATE: u32 = 0x00cb_e8d0;
    const INVERSE_SCALE: u32 = 0x0126_7bcc;
    const SHAPE_SET: u32 = 0x7000_000c;
    const DELETE_THIS: u32 = 0x7000_0004;

    #[test]
    fn collision_box_rtti() {
        Diff::new(entry!(
            0x00c6_d250,
            cc::bhk_collision_box_get_rtti(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x14)])
        .run()
        .assert_same();
    }

    #[test]
    fn collision_box_deleting_destructor_frees_the_aligned_block() {
        Diff::new(entry!(
            0x00c6_d260,
            cc::bhk_collision_box_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.register(COLLISION_BOX_DESTRUCT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            let block = e.mem.alloc(0x40);
            let this = block + 8;
            e.mem.set_u8(this - 1, 8);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn list_shape_constructor() {
        Diff::new(entry!(0x00c6_d290, cc::fn_00c6d290(Ptr, u32) -> Ptr))
            .hk()
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, _| {
                for counter in [0x0126_80f8, 0x0126_86d0, 0x0126_81a0] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                e.register(LIST_SHAPE_INIT, nothing);
                vec![e.mem.alloc(0x14), 0x1234]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn list_shape_rtti() {
        Diff::new(entry!(0x00c6_d310, cc::bhk_list_shape_get_rtti(Ptr) -> u32))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| vec![e.mem.alloc(0x14)])
            .run()
            .assert_same();
    }

    #[test]
    fn list_shape_deleting_destructor() {
        Diff::new(entry!(
            0x00c6_d320,
            cc::bhk_list_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.register(LIST_SHAPE_DESTRUCT, nothing);
            e.register(FREE_SIZED, nothing);
            vec![e.mem.alloc(0x14), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_referenced_object_teardown() {
        for object in [0u32, 0x1234] {
            Diff::new(entry!(0x00c6_d340, cc::fn_00c6d340()))
                .hk()
                .setup(move |e, _| {
                    e.map(STATIC_REFERENCED_OBJECT, 4);
                    e.set_global(STATIC_REFERENCED_OBJECT, object);
                    let thread = e.tls();
                    e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                    e.register(REMOVE_REFERENCE, nothing);
                    vec![]
                })
                .run()
                .assert_same();
        }
    }

    #[test]
    fn static_ni_pointer_teardown() {
        // The release count: 0 deletes the object, 1 keeps it.
        for count in [0i32, 1] {
            Diff::new(entry!(0x00c6_d3c0, cc::fn_00c6d3c0()))
                .hk()
                .setup(move |e, _| {
                    let object = e.mem.alloc(0x10);
                    e.map(STATIC_NI_POINTER, 4);
                    e.set_global(STATIC_NI_POINTER, object);
                    e.register_double(INTERLOCKED_DECREMENT, move |_, _| answer(count as u32));
                    put_vtable_at(e, 0x7000_1000, &[(4, DELETE_THIS)]);
                    e.register(DELETE_THIS, nothing);
                    e.mem.set_u32(object, 0x7000_1000);
                    vec![]
                })
                .run()
                .assert_same();
        }
    }

    #[test]
    fn set_shape_reaches_the_phantom() {
        // 0: no proxy; 1: no phantom; 2: same shape; 3: new shape, no world;
        // 4: new shape in a world.
        Diff::new(entry!(
            0x00c6_d3f0,
            cc::bhk_character_controller_set_shape(Ctl, u32, u32) -> bool
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Word, Input::Word])
        .setup(|e, c| {
            let proxy = e.mem.alloc(0x40);
            let phantom = e.mem.alloc(0x20);
            let shape = e.mem.alloc(0x10);
            let world = 0x7000u32;
            e.mem.set_u32(shape + 8, 0x6000);
            let case = c.word(0);
            e.mem
                .set_u32(phantom + 0x10, if case == 2 { 0x6000 } else { 0x5000 });
            e.mem
                .set_u32(phantom + 8, if case == 4 { world } else { 0 });
            e.mem.set_u32(proxy + 0x30, phantom);
            for call in [HKP_GET_POSITION, WORLD_REMOVE_PHANTOM, WORLD_ADD_PHANTOM] {
                e.register(call, nothing);
            }
            put_vtable_at(e, 0x7000_2000, &[(0xc, SHAPE_SET)]);
            e.register(SHAPE_SET, nothing);
            e.mem.set_u32(phantom, 0x7000_2000);
            let this = controller(e);
            // `UnMarkRead` runs for real: `this`'s slot 0x94 is a double.
            put_vtable_at(e, 0x7000_6000, &[(0x94, UN_MARK_SLOT)]);
            e.register(UN_MARK_SLOT, nothing);
            e.mem.set_u32(this, 0x7000_6000);
            if case != 0 {
                e.mem.set_u32(this + 8, proxy);
            }
            vec![this, shape, 0]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collision_box_update_when_present() {
        Diff::new(entry!(0x00c6_d4a0, cc::fn_00c6d4a0(Ctl)))
            .hk()
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                e.register(COLLISION_BOX_UPDATE, nothing);
                let this = controller(e);
                if c.word(0) != 0 {
                    e.mem.set_u32(this + 0x598, 0x1234);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn jump_height_scales() {
        Diff::new(entry!(0x00c6_d4b0, cc::fn_00c6d4b0(Ctl, f32)))
            .hk()
            .inputs(&[Input::Word, Input::F32])
            .setup(|e, c| {
                e.map(INVERSE_SCALE, 4);
                e.set_global(INVERSE_SCALE, 0.5f32);
                let this = controller(e);
                e.mem.set_u32(this + 0x520, 7);
                vec![this, c.f32(1).to_bits()]
            })
            .run()
            .assert_same();
    }

    const ZERO_VECTOR: u32 = 0x0126_7e30;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SET_AV_OBJECT: u32 = 0x00c8_5c10;
    const WORLD_OBJECT_PASS: u32 = 0x00c8_5ce0;
    const SHAPE_LAYER: u32 = 0x00c8_4f10;
    const LAYER_CALLBACK: u32 = 0x0126_7bc8;
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    const POINT_DEFAULT: u32 = 0x011f_426c;
    const CALLBACK: u32 = 0x7000_3000;

    #[test]
    fn apply_velocity_mod_adds_or_clears() {
        // 0: time 0 (clear); 1: time 2, flags clear (add); 2: time 2, flag 0x800 (keep).
        Diff::new(entry!(
            0x00c6_d5c0,
            cc::bhk_character_controller_apply_velocity_mod(Ctl)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let this = controller(e);
            let case = c.word(0);
            e.mem
                .set_f32(this + 0x524, [0.0f32, 2.0, 2.0][case as usize]);
            e.mem.set_u32(this + 0x414, [0u32, 0, 0x800][case as usize]);
            for lane in 0..4u32 {
                e.mem.set_f32(this + 0x500 + 4 * lane, 0.5 + lane as f32);
                e.mem.set_f32(this + 0x4f0 + 4 * lane, 1.0 + lane as f32);
            }
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn transformed_point_through_the_maths_family() {
        Diff::new(entry!(0x00c6_d620, cc::fn_00c6d620(Ptr, u32, u32)))
            .hk()
            .inputs(&[Input::Word, Input::Word, Input::Word])
            .setup(|e, _| {
                let source = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_f32(source + 4 * word, 0.5 + word as f32);
                }
                let transform = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_f32(transform + 4 * word, (word as f32) * 0.25);
                }
                let out = e.mem.alloc(0x10);
                vec![source, transform, out]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_thirty_four_bytes_quieting_floats() {
        Diff::new(entry!(0x00c6_d670, cc::fn_00c6d670(Ptr, Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
            .setup(|e, _| {
                let dst = e.mem.alloc(0x40);
                let src = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_u32(src + 4 * word, 0x3f80_0000 + word);
                }
                // A signalling NaN at +0x20 is quieted by the load/store.
                e.mem.set_u32(src + 0x20, 0x7f80_0001);
                e.mem.set_u32(src + 0x30, 0x1234_5678);
                vec![dst, src]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn world_object_pass_reaches_both() {
        Diff::new(entry!(0x00c6_d770, cc::fn_00c6d770(Ctl, u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
            .setup(|e, c| {
                e.register(WORLD_OBJECT_PASS, nothing);
                let this = controller(e);
                let mask = c.word(0);
                if mask & 1 != 0 {
                    e.mem.set_u32(this + 0x594, 0x1000);
                }
                if mask & 2 != 0 {
                    e.mem.set_u32(this + 0x598, 0x2000);
                }
                vec![this, c.word(1)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn set_ni_object_reaches_both() {
        Diff::new(entry!(
            0x00c6_d7a0,
            cc::bhk_character_controller_set_ni_object(Ctl, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
        .setup(|e, c| {
            e.register(SET_AV_OBJECT, nothing);
            let this = controller(e);
            let mask = c.word(0);
            if mask & 1 != 0 {
                e.mem.set_u32(this + 0x594, 0x1000);
            }
            if mask & 2 != 0 {
                e.mem.set_u32(this + 0x598, 0x2000);
            }
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn layer_filter_answers() {
        // 0,1: no check; 2: no shape; 3: shape without a Havok object; 4: layer -1,
        // no callback; 5: layer asked, no callback; 6,7: the callback blocks or not.
        Diff::new(entry!(
            0x00c6_d7e0,
            cc::fn_00c6d7e0(u32, u8, u8, i32) -> u8
        ))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Word,
            Input::Word,
            Input::Word,
        ])
        .setup(|e, c| {
            let case = c.word(0);
            e.map(LAYER_CALLBACK, 4);
            e.register(SHAPE_LAYER, |_, _| answer(9));
            let hk = e.mem.alloc(0x20);
            e.mem.set_u32(hk + 0x10, 0x1234_5678);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape + 8, hk);
            let (shape, check, fallback, layer, callback) = match case {
                0 => (shape, 0, 0, 0, 0),
                1 => (shape, 0, 1, 0, 0),
                2 => (0, 1, 0, 0, 0),
                3 => (e.mem.alloc(0x10), 1, 0, 0, 0),
                4 => (shape, 1, 0, -1, 0),
                5 => (shape, 1, 0, 5, 0),
                6 => (shape, 1, 0, 5, CALLBACK),
                _ => (shape, 1, 0, 5, CALLBACK),
            };
            e.set_global(LAYER_CALLBACK, callback);
            if callback != 0 {
                let blocked = u32::from(case == 6);
                e.register_double(CALLBACK, move |_, _| answer(blocked));
            }
            vec![shape, check as u32, fallback as u32, layer as u32]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn property_search_locks_around_it() {
        // 0: no Havok object; 1: the property is there; 2: it is not.
        Diff::new(entry!(0x00c6_d8a0, cc::fn_00c6d8a0(Ptr, u32) -> bool))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
            .setup(|e, c| {
                e.register(EMPTY_LOCK, nothing);
                let this = e.mem.alloc(0x10);
                let case = c.word(0);
                if case != 0 {
                    let hk = e.mem.alloc(0x80);
                    e.mem.set_u32(this + 8, hk);
                    let data = e.mem.alloc(0x20);
                    e.mem.set_u32(hk + 0x78, data);
                    e.mem.set_i32(hk + 0x7c, 2);
                    e.mem.set_u32(data, 0x1000);
                    e.mem
                        .set_u32(data + 0x10, if case == 1 { 0x1300 } else { 0x1400 });
                }
                vec![this, 0x1300]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn property_target_reaches_its_word() {
        // 0: no object; 1: the property is there; 2: it is not.
        Diff::new(entry!(0x00c6_d900, cc::fn_00c6d900(u32) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let case = c.word(0);
                if case == 0 {
                    return vec![0];
                }
                let object = e.mem.alloc(0x80);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(object + 0x78, data);
                e.mem.set_i32(object + 0x7c, 1);
                let key = if case == 1 { 0x1300 } else { 0x1400 };
                e.mem.set_u32(data, key);
                let target = e.mem.alloc(0x100);
                e.mem.set_u32(data + 8, target);
                e.mem.set_u32(target + 0xc0, 0xabcd);
                vec![object]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn shape_getter_is_signed() {
        Diff::new(entry!(
            0x00c6_d960,
            cc::bhk_character_controller_get_shape(Ctl) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[u32::MAX, 0, 1, 2])])
        .setup(|e, c| {
            let this = controller(e);
            e.mem.set_i32(this + 0x59c, c.word(0) as i32);
            for slot in 0..4u32 {
                e.mem.set_u32(this + 0x5a4 + 4 * slot, 0x9000 + slot);
            }
            // The word before the array, which a wrapped index would read.
            e.mem.set_u32(this + 0x5a0, 0xdead);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn closest_collector_deleting_destructor() {
        Diff::new(entry!(
            0x00c6_d9c0,
            cc::hkp_closest_cd_point_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            let allocator = e.mem.alloc(0x40);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 8, FREE_SLOT);
            e.mem.set_u32(allocator, table);
            route_memory(e, router);
            e.register(FREE_SLOT, nothing);
            vec![e.mem.alloc(0x80), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn closest_collector_point_defaults() {
        Diff::new(entry!(0x00c6_d9f0, cc::fn_00c6d9f0(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.map(POINT_DEFAULT, 12);
                for lane in 0..3u32 {
                    e.mem.set_u32(POINT_DEFAULT + 4 * lane, 0x4000 + lane);
                }
                let this = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_u32(this + 4 * word, 0x5555_5555);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    const MOTION_TYPE_TEST: u32 = 0x00c8_cce0;
    const GET_MASS: u32 = 0x00c8_6430;
    const BLOCKING_MASS: u32 = 0x0126_7bc0;
    const PROXY_PART_74: u32 = 0x00ca_c900;
    const ADD_PROPERTY: u32 = 0x00cd_2be0;

    #[test]
    fn find_bs_reference_reads_the_property() {
        // 0: no object; 1: the property is there; 2: it is not.
        Diff::new(entry!(
            0x00c6_dec0,
            cc::bhk_character_controller_find_bs_reference(u32, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, c| {
            let case = c.word(0);
            if case == 0 {
                return vec![0x1300, 0];
            }
            let object = e.mem.alloc(0x80);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(object + 0x78, data);
            e.mem.set_i32(object + 0x7c, 1);
            e.mem.set_u32(data, if case == 1 { 0x1300 } else { 0x1400 });
            e.mem.set_u32(data + 8, 0xabcd);
            vec![0x1300, object]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blocking_body_test() {
        // 0: null; 1: motion type passes, mass above the limit; 2: passes, not above;
        // 3: does not pass, flags 6; 4: does not pass, flags 5.
        Diff::new(entry!(0x00c6_def0, cc::fn_00c6def0(u32) -> bool))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let case = c.word(0);
                if case == 0 {
                    return vec![0];
                }
                let body = e.mem.alloc(0x100);
                e.mem.set_u8(body + 0xe8, u8::from(case <= 2));
                e.mem.set_u32(body + 0x2c, if case == 3 { 6 } else { 5 });
                e.map(BLOCKING_MASS, 4);
                e.set_global(BLOCKING_MASS, 95.0f32);
                e.register(MOTION_TYPE_TEST, |e, a| {
                    let kind = e.mem.u32(a[0]);
                    Ret {
                        eax: u32::from(kind == 1),
                        ..Ret::default()
                    }
                });
                let mass = if case == 1 { 100.0f32 } else { 50.0 };
                e.register_double(GET_MASS, move |_, _| Ret {
                    st0: f64::from(mass),
                    ..Ret::default()
                });
                vec![body]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn clears_the_proxy_part() {
        // 0: no proxy object; 1: no Havok proxy; 2: both.
        Diff::new(entry!(0x00c6_e030, cc::fn_00c6e030(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let case = c.word(0);
                if case == 0 {
                    return vec![0];
                }
                let this = e.mem.alloc(0x20);
                if case == 2 {
                    e.mem.set_u32(this + 8, 0x1234);
                }
                let part = e.mem.alloc(0x10);
                e.mem.set_u32(part + 4, 0xffff_ffff);
                e.register_double(PROXY_PART_74, move |_, _| answer(part));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn property_added_once() {
        // 0: no phantom; 1: phantom with a Havok object and no property; 2: the
        // property is there already; 3: the phantom has no Havok object.
        Diff::new(entry!(0x00c6_e050, cc::fn_00c6e050(Ctl, u32, i32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word, Input::Word])
            .setup(|e, c| {
                let case = c.word(0);
                e.register(EMPTY_LOCK, nothing);
                e.register(ADD_PROPERTY, nothing);
                let this = controller(e);
                if case == 0 {
                    return vec![this, 0x1300, 0xffff_ffff];
                }
                let phantom = e.mem.alloc(0x20);
                e.set(Ptr::new(this), cc::Ctl::spShapePhantom, phantom);
                if case != 3 {
                    let hk = e.mem.alloc(0x80);
                    e.mem.set_u32(phantom + 8, hk);
                    let data = e.mem.alloc(0x20);
                    e.mem.set_u32(hk + 0x78, data);
                    e.mem.set_i32(hk + 0x7c, 1);
                    e.mem.set_u32(data, if case == 2 { 0x1300 } else { 0x1400 });
                }
                vec![this, 0x1300, 0xffff_ffff]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn fall_time_accumulates() {
        let values: [(f32, f32); 3] = [(0.5, 1.25), (1.0 / 3.0, 0.1), (-2.0, 4.0)];
        Diff::new(entry!(0x00c6_e2e0, cc::fn_00c6e2e0(Ctl)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                let (step, fall) = values[c.word(0) as usize];
                let this = controller(e);
                e.mem.set_f32(this + 0x4e8, step);
                e.mem.set_f32(this + 0x548, fall);
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// The controller with (or without) `field`'s object, whose word is 0x7777.
    fn body_getter_setup(e: &mut Engine, c: &Case, field: u32) -> Vec<u32> {
        let this = controller(e);
        if c.word(0) != 0 {
            let object = e.mem.alloc(0x100);
            let at = [0x60c, 0x630, 0x638][field as usize];
            e.mem.set_u32(this + at, object);
            if field == 2 {
                e.mem.set_u32(object + 0xc0, 0x7777);
            } else {
                e.mem.set_u32(object + 0xc, 0x7777);
            }
        }
        vec![this]
    }

    #[test]
    fn support_body_word() {
        Diff::new(entry!(0x00c6_fd20, cc::fn_00c6fd20(Ctl) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| body_getter_setup(e, c, 0))
            .run()
            .assert_same();
    }

    #[test]
    fn bumped_body_word() {
        Diff::new(entry!(0x00c6_fd40, cc::fn_00c6fd40(Ctl) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| body_getter_setup(e, c, 1))
            .run()
            .assert_same();
    }

    #[test]
    fn bumped_proxy_word() {
        Diff::new(entry!(0x00c6_fd60, cc::fn_00c6fd60(Ctl) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| body_getter_setup(e, c, 2))
            .run()
            .assert_same();
    }

    #[test]
    fn frees_the_hk_array() {
        // 0: a positive capacity; 1: the flags word is negative.
        Diff::new(entry!(0x00c7_2210, cc::fn_00c72210(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let allocator = e.mem.alloc(0x40);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x10, FREE_SLOT);
                e.mem.set_u32(allocator, table);
                route_memory(e, router);
                e.register(FREE_SLOT, nothing);
                let this = e.mem.alloc(0x20);
                let data = e.mem.alloc(0x30);
                e.mem.set_u32(this + 0xc, data);
                e.mem.set_u32(this + 0x10, 3);
                let capacity = if c.word(0) == 0 { 4 } else { 0x8000_0004 };
                e.mem.set_u32(this + 0x14, capacity);
                vec![this]
            })
            .run()
            .assert_same();
    }

    const GET_AV_OBJECT: u32 = 0x00c8_5c80;
    const IS_KIND_OF: u32 = 0x0065_3290;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const CAPSULE_SHAPE_RTTI: u32 = 0x0126_832c;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const HKP_SET_POSITION: u32 = 0x00ca_c920;
    const COPY_POINT: u32 = 0x0045_8620;
    const SCENE_GET_ROOT: u32 = 0x7000_000c;

    #[test]
    fn display_geometry_is_found_by_name() {
        // 0: the flag is off; 1: no phantom; 2: a match at the second child;
        // 3: no child matches (the flag is cleared).
        Diff::new(entry!(
            0x00c6_e0b0,
            cc::bhk_character_controller_find_display_geometry(Ctl) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let case = c.word(0);
            let this = controller(e);
            if case == 0 {
                e.mem.set_u32(this + 0x414, 0);
                return vec![this];
            }
            e.mem.set_u32(this + 0x414, 0x8000);
            if case == 1 {
                return vec![this];
            }
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x594, phantom);
            let scene = e.mem.alloc(0x40);
            e.register_double(GET_AV_OBJECT, move |_, _| answer(scene));
            put_vtable_at(e, 0x7000_1000, &[(0xc, SCENE_GET_ROOT)]);
            e.mem.set_u32(scene, 0x7000_1000);
            let root = e.mem.alloc(0x100);
            let root_children = e.mem.alloc(0x10);
            let first = e.mem.alloc(0x20);
            e.register_double(SCENE_GET_ROOT, move |_, _| answer(root));
            e.mem.set_u16(root + 0xa6, 1);
            e.mem.set_u32(root + 0xa0, root_children);
            e.mem.set_u32(root_children, first);
            let node = e.mem.alloc(0x100);
            e.register_double(IS_KIND_OF, move |_, _| answer(node));
            let node_children = e.mem.alloc(0x10);
            let child_a = e.mem.alloc(0x20);
            let child_b = e.mem.alloc(0x20);
            e.mem.set_u16(node + 0xa6, 2);
            e.mem.set_u32(node + 0xa0, node_children);
            e.mem.set_u32(node_children, child_a);
            e.mem.set_u32(node_children + 4, child_b);
            e.register_double(FIXED_STRING_CREATE, move |_, _| answer(0x4242));
            e.mem.set_u32(child_a + 8, 0x1111);
            e.mem
                .set_u32(child_b + 8, if case == 2 { 0x4242 } else { 0x2222 });
            e.map(EMPTY_FIXED_STRING, 4);
            e.set_global(EMPTY_FIXED_STRING, 0u32);
            e.register(INTERLOCKED_DECREMENT, nothing);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn radius_moves_the_capsule_vertices() {
        // 0: no shape; 1: a shape that is not a capsule; 2: a capsule without a Havok
        // shape; 3: a capsule with one.
        Diff::new(entry!(
            0x00c6_e180,
            cc::bhk_character_controller_set_radius(Ctl, f32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
        .setup(|e, c| {
            e.map(DEFAULT_RADIUS, 4);
            e.set_global(DEFAULT_RADIUS, 0.1f32);
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
            }
            let this = controller(e);
            let case = c.word(0);
            if case == 0 {
                return vec![this, c.f32(1).to_bits()];
            }
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x5a4, shape);
            let capsule = e.mem.alloc(0x20);
            e.register_double(IS_KIND_OF, move |_, _| {
                answer(if case >= 2 { capsule } else { 0 })
            });
            if case >= 2 {
                let hk = e.mem.alloc(0x40);
                if case == 3 {
                    e.mem.set_u32(capsule + 8, hk);
                    e.mem.set_f32(hk + 0x10, 0.5);
                    for lane in 0..4u32 {
                        e.mem.set_f32(hk + 0x20 + 4 * lane, 1.0 + lane as f32);
                        e.mem.set_f32(hk + 0x30 + 4 * lane, 5.0 + lane as f32);
                    }
                }
            }
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn position_getter_rotates_the_centre() {
        // 0: no phantom or proxy; 1: both.
        Diff::new(entry!(
            0x00c6_e300,
            cc::bhk_character_controller_get_position_ov2(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
            }
            let this = controller(e);
            let out = e.mem.alloc(0x10);
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x594, phantom);
            let hk = e.mem.alloc(0x100);
            e.mem.set_u32(phantom + 8, hk);
            for word in 0..16u32 {
                e.mem.set_f32(hk + 0xb0 + 4 * word, (word as f32) * 0.25);
            }
            if c.word(0) != 0 {
                // `UnMarkRead` runs for real: `this`'s slot 0x94 is a double.
                put_vtable_at(e, 0x7002_3000, &[(0x94, UN_MARK_SLOT)]);
                e.register(UN_MARK_SLOT, nothing);
                e.mem.set_u32(this, 0x7002_3000);
                let proxy = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, proxy);
                e.register(HKP_GET_POSITION, |_, _| answer(ZERO_VECTOR));
            }
            for lane in 0..4u32 {
                e.mem.set_f32(this + 0x570 + 4 * lane, 0.5 * lane as f32);
            }
            vec![this, out]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn position_setter_writes_the_proxy() {
        // 0: no proxy; 1: a proxy.
        Diff::new(entry!(
            0x00c6_e390,
            cc::bhk_character_controller_set_position_ov2(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let this = controller(e);
            let position = e.mem.alloc(0x10);
            for lane in 0..4u32 {
                e.mem.set_f32(position + 4 * lane, 1.0 + lane as f32);
                e.mem.set_f32(this + 0x570 + 4 * lane, 0.5 * lane as f32);
            }
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x594, phantom);
            let hk = e.mem.alloc(0x100);
            e.mem.set_u32(phantom + 8, hk);
            for word in 0..16u32 {
                e.mem.set_f32(hk + 0xb0 + 4 * word, (word as f32) * 0.125);
            }
            if c.word(0) != 0 {
                let proxy = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, proxy);
                put_vtable_at(e, 0x7002_2000, &[(0x98, UN_MARK_SLOT)]);
                e.mem.set_u32(this, 0x7002_2000);
                e.register(UN_MARK_SLOT, nothing);
                e.register(HKP_SET_POSITION, nothing);
            }
            vec![this, position]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn fall_distance_uses_the_position() {
        // 0: no start height; 1: a start height.
        Diff::new(entry!(
            0x00c7_0550,
            cc::bhk_character_controller_get_fall_distance(Ctl) -> f32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let this = controller(e);
            e.mem
                .set_f32(this + 0x544, if c.word(0) == 0 { 0.0 } else { 100.0 });
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
                e.mem.set_f32(this + 0x570 + 4 * lane, 0.0);
            }
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x594, phantom);
            let hk = e.mem.alloc(0x100);
            e.mem.set_u32(phantom + 8, hk);
            for word in 0..16u32 {
                e.mem.set_f32(hk + 0xb0 + 4 * word, (word as f32) * 0.5);
            }
            e.register(COPY_POINT, |e, a| {
                for word in 0..4 {
                    let w = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, w);
                }
                answer(a[0])
            });
            vec![this]
        })
        .run()
        .assert_same();
    }

    /// The constant pages the quaternion maths reads, with the values the exe holds
    /// (from `typed_havok.rs`'s world and motion world).
    fn havok_world(e: &mut Engine) {
        const ONE: u32 = 0x3f80_0000;
        const SIGN: u32 = 0x8000_0000;
        for page in [
            0x0101_1000,
            0x0101_2000,
            0x0101_6000,
            0x0101_7000,
            0x0102_1000,
            0x010c_4000,
            0x010c_7000,
            0x010c_8000,
            0x010d_4000,
            0x011b_3000,
            0x0126_7000,
            0x0126_8000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(0x0101_1d78, 0);
        e.mem.set_u32(0x0101_2068, ONE);
        e.mem.set_u32(0x010c_4990, SIGN);
        e.mem.set_u32(0x010c_7180, ONE);
        e.mem.set_u32(0x0101_1588, 0);
        e.mem.set_u64(0x0101_1588, 0x3fe0_0000_0000_0000);
        e.mem.set_u64(0x0102_1928, 0x4008_0000_0000_0000);
        e.mem.set_u64(0x010d_4020, 0x42e8_ba2e_42e8_ba2e);
        e.mem.set_u64(0x010d_4010, 0x4840_2020_4840_2020);
        e.mem.set_u32(0x0101_6248, 0x3f00_0000);
        e.mem.set_u32(0x0101_7718, 0x4040_0000);
    }

    const X87_FIRST_TRIG: u32 = 0x00ec_9f70;
    const X87_SECOND_TRIG: u32 = 0x00ec_a0a0;
    const MATRIX3_MUL: u32 = 0x00cd_5680;
    const PHANTOM_SET_TRANSFORM: u32 = 0x00c9_e910;
    const FLOAT_NEGATIVE_ZERO: u32 = 0x010c_4990;
    const HALF: u32 = 0x0101_1588;
    const MINUS_ONE: u32 = 0x0101_a6b0;

    #[test]
    fn member_teardown_releases_twice_then_the_ni_pointer() {
        // 0: nothing; 1: both references; 2: only the NiPointer.
        Diff::new(entry!(0x00c6_de10, cc::fn_00c6de10(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.register(REMOVE_REFERENCE, nothing);
                e.register(INTERLOCKED_DECREMENT, |_, _| answer(1));
                let this = e.mem.alloc(0x100);
                match c.word(0) {
                    0 => {}
                    1 => {
                        e.mem.set_u32(this + 0xa4, 0x1234);
                        e.mem.set_u32(this + 0xa0, 0x5678);
                    }
                    _ => {
                        e.mem.set_u32(this + 0xa0, 0x5678);
                    }
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn shape_following() {
        // 0: null; 1: type 10 following to a kept type; 2: type 10 to an unkept type;
        // 3: a kept type directly; 4: an unkept one.
        Diff::new(entry!(0x00c6_ead0, cc::fn_00c6ead0(u32) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let case = c.word(0);
                if case == 0 {
                    return vec![0];
                }
                let shape = e.mem.alloc(0x40);
                match case {
                    1 => {
                        e.mem.set_u32(shape + 0xc, 10);
                        let inner = e.mem.alloc(0x40);
                        e.mem.set_u32(shape + 0x34, inner);
                        e.mem.set_u32(inner + 0xc, 0x17);
                    }
                    2 => {
                        e.mem.set_u32(shape + 0xc, 10);
                        let inner = e.mem.alloc(0x40);
                        e.mem.set_u32(shape + 0x34, inner);
                        e.mem.set_u32(inner + 0xc, 5);
                    }
                    3 => e.mem.set_u32(shape + 0xc, 0x1e),
                    _ => e.mem.set_u32(shape + 0xc, 7),
                }
                vec![shape]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn pitch_and_roll_rotate_the_transform() {
        // 0: no angles; 1: pitch with its flag; 2: roll with its flag; 3: angles
        // without flags.
        Diff::new(entry!(
            0x00c6_e420,
            cc::bhk_character_controller_apply_pitch_and_roll(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .ignore_calls(&[0x0056_11e0, 0x0056_1440, 0x0068_15c0, 0x004a_3c90])
        .setup(|e, c| {
            havok_world(e);
            let rotation = e.mem.alloc(0x10);
            for lane in 0..4u32 {
                e.mem.set_f32(rotation + 4 * lane, 0.25 * (lane + 1) as f32);
            }
            let this = controller(e);
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x594, phantom);
            let hk = e.mem.alloc(0x100);
            e.mem.set_u32(phantom + 8, hk);
            for word in 0..16u32 {
                e.mem.set_f32(hk + 0xb0 + 4 * word, 0.125 * word as f32);
            }
            let case = c.word(0);
            e.mem
                .set_f32(this + 0x550, if case == 1 || case == 3 { 0.5 } else { 0.0 });
            e.mem.set_f32(
                this + 0x554,
                if case == 2 || case == 3 { 0.25 } else { 0.0 },
            );
            e.mem.set_u32(
                this + 0x414,
                if case == 3 {
                    0
                } else {
                    0x0200_0000 | 0x0400_0000
                },
            );
            e.register(X87_FIRST_TRIG, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            e.register(X87_SECOND_TRIG, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            e.register(MATRIX3_MUL, nothing);
            e.register(PHANTOM_SET_TRANSFORM, nothing);
            e.register(EMPTY_LOCK, nothing);
            vec![this, rotation]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn front_back_points() {
        // 0: flag off; 1: shape type 9; 2: another type.
        Diff::new(entry!(
            0x00c6_e820,
            cc::bhk_character_controller_init_front_back(Ctl)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(FLOAT_ZERO, 4);
            e.set_global(FLOAT_ZERO, 0f32.to_bits());
            e.map(HALF, 8);
            e.set_global(HALF, 0.5f64);
            e.map(MINUS_ONE, 8);
            e.set_global(MINUS_ONE, -1.0f64);
            let this = controller(e);
            let case = c.word(0);
            e.mem.set_u32(this + 0x414, u32::from(case != 0));
            e.mem.set_f32(this + 0x5f0, 1.5);
            e.mem.set_f32(this + 0x5f4, 3.0);
            e.mem.set_f32(this + 0x470, 0.25);
            if case != 0 {
                let proxy = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, proxy);
                let phantom = e.mem.alloc(0x40);
                e.mem.set_u32(proxy + 0x30, phantom);
                let shape = e.mem.alloc(0x20);
                e.mem.set_u32(phantom + 0x10, shape);
                e.mem.set_u32(shape + 0xc, if case == 1 { 9 } else { 3 });
                let hk = e.mem.alloc(0x100);
                e.mem.set_u32(phantom + 8, hk);
                for word in 0..16u32 {
                    e.mem.set_f32(hk + 0xb0 + 4 * word, 0.125 * word as f32);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
    const NODE_CHILD_AT: u32 = 0x0045_bc00;
    const SET_NAME: u32 = 0x00a5_b950;
    const DISPLAY_ARGUMENT: u32 = 0x011a_9b7c;
    const NODE_ADD_CHILD: u32 = 0x7000_00dc;
    const SHAPE_DISPLAY: u32 = 0x7000_00d4;
    const PARENT_REMOVE: u32 = 0x7000_00e4;

    /// An `NiNode`-like object with a vtable holding `entries`, a scale and a child list.
    fn ni_node(e: &mut Engine, entries: &[(u32, u32)], children: &[u32]) -> u32 {
        let node = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x100);
        e.mem.set_u32(node, table);
        for (offset, target) in entries {
            e.mem.set_u32(table + offset, *target);
        }
        e.mem.set_u16(node + 0xa6, children.len() as u16);
        let list = e.mem.alloc(4 * children.len().max(1) as u32);
        e.mem.set_u32(node + 0xa0, list);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *child);
        }
        node
    }

    #[test]
    fn display_geometry_is_built() {
        // 0: the node is given; 1: it is found from the phantom (no children);
        // 2: no phantom; 3: the display exists already.
        Diff::new(entry!(
            0x00c6_fd80,
            cc::bhk_character_controller_build_display_geometry(Ctl, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let case = c.word(0);
            let this = controller(e);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            e.map(EMPTY_FIXED_STRING, 4);
            e.set_global(EMPTY_FIXED_STRING, 0u32);
            e.register(INTERLOCKED_DECREMENT, |_, _| answer(1));
            let shape = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x5a4, shape);
            e.mem
                .set_u32(this + 0x414, if case == 3 { 0x8000 } else { 0 });
            let node = ni_node(e, &[(0xdc, NODE_ADD_CHILD), (0xe4, PARENT_REMOVE)], &[]);
            e.mem.set_f32(node + 0x98, 2.0);
            for lane in 0..4u32 {
                e.mem.set_f32(this + 0x570 + 4 * lane, 0.5 * lane as f32);
            }
            if case == 3 {
                // FindDisplayGeometry: the flag on, the chain complete, the name matching.
                let phantom = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x594, phantom);
                let scene = e.mem.alloc(0x40);
                e.register_double(GET_AV_OBJECT, move |_, _| answer(scene));
                put_vtable_at(e, 0x7000_1000, &[(0xc, SCENE_GET_ROOT)]);
                e.mem.set_u32(scene, 0x7000_1000);
                let root = e.mem.alloc(0x100);
                let root_table = e.mem.alloc(0x100);
                e.mem.set_u32(root, root_table);
                e.mem.set_u32(root_table + 0xdc, NODE_ADD_CHILD);
                e.register_double(SCENE_GET_ROOT, move |_, _| answer(root));
                let root_children = e.mem.alloc(0x10);
                let first = e.mem.alloc(0x20);
                e.mem.set_u16(root + 0xa6, 1);
                e.mem.set_u32(root + 0xa0, root_children);
                e.mem.set_u32(root_children, first);
                let group = e.mem.alloc(0x100);
                e.register_double(IS_KIND_OF, move |_, _| answer(group));
                e.mem.set_u16(group + 0xa6, 1);
                let group_children = e.mem.alloc(0x10);
                e.mem.set_u32(group + 0xa0, group_children);
                let display = e.mem.alloc(0x20);
                e.mem.set_u32(group_children, display);
                e.register(FIXED_STRING_CREATE, |_, _| answer(0x4242));
                e.mem.set_u32(display + 8, 0x4242);
                return vec![this, node];
            }
            if case != 2 {
                let phantom = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x594, phantom);
                let scene = e.mem.alloc(0x40);
                e.register_double(GET_AV_OBJECT, move |_, _| answer(scene));
                put_vtable_at(e, 0x7000_1000, &[(0xc, SCENE_GET_ROOT)]);
                e.mem.set_u32(scene, 0x7000_1000);
                let root = e.mem.alloc(0x100);
                let root_table = e.mem.alloc(0x100);
                e.mem.set_u32(root, root_table);
                e.mem.set_u32(root_table + 0xdc, NODE_ADD_CHILD);
                e.register_double(SCENE_GET_ROOT, move |_, _| answer(root));
                e.mem.set_u16(root + 0xa6, 0);
            }
            e.register(HEAP_ALLOCATE, |e, _| answer(e.mem.alloc(0xac)));
            e.register(NODE_CONSTRUCT, |_, a| answer(a[0] + 0x10));
            e.register(NODE_ADD_CHILD, nothing);
            e.register(SET_NAME, nothing);
            e.register(FIXED_STRING_CREATE, |_, _| answer(0x5151));
            e.register(COPY_POINT, |e, a| {
                for word in 0..4 {
                    let w = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, w);
                }
                answer(a[0])
            });
            e.register(SHAPE_DISPLAY, nothing);
            let shape_table = e.mem.alloc(0x100);
            e.mem.set_u32(shape_table + 0xd4, SHAPE_DISPLAY);
            e.mem.set_u32(shape, shape_table);
            vec![this, node]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn display_geometry_is_killed() {
        // 0: no display; 1: a parent hands one back; 2: the node has no parent.
        Diff::new(entry!(
            0x00c6_ffc0,
            cc::bhk_character_controller_kill_display_geometry(Ctl)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let case = c.word(0);
            let this = controller(e);
            e.mem
                .set_u32(this + 0x414, if case == 0 { 0 } else { 0x8000 });
            if case != 0 {
                let phantom = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x594, phantom);
                let scene = e.mem.alloc(0x40);
                e.register_double(GET_AV_OBJECT, move |_, _| answer(scene));
                put_vtable_at(e, 0x7000_1000, &[(0xc, SCENE_GET_ROOT)]);
                e.mem.set_u32(scene, 0x7000_1000);
                let root = e.mem.alloc(0x100);
                let root_table = e.mem.alloc(0x100);
                e.mem.set_u32(root, root_table);
                e.mem.set_u32(root_table + 0xdc, NODE_ADD_CHILD);
                e.register_double(SCENE_GET_ROOT, move |_, _| answer(root));
                let root_children = e.mem.alloc(0x10);
                let first = e.mem.alloc(0x20);
                e.mem.set_u16(root + 0xa6, 1);
                e.mem.set_u32(root + 0xa0, root_children);
                e.mem.set_u32(root_children, first);
                let group = e.mem.alloc(0x100);
                e.register_double(IS_KIND_OF, move |_, _| answer(group));
                e.mem.set_u16(group + 0xa6, 1);
                let group_children = e.mem.alloc(0x10);
                e.mem.set_u32(group + 0xa0, group_children);
                let display = e.mem.alloc(0x20);
                e.mem.set_u32(group_children, display);
                e.register(FIXED_STRING_CREATE, |_, _| answer(0x4242));
                e.mem.set_u32(display + 8, 0x4242);
                if case == 1 {
                    let parent = e.mem.alloc(0x40);
                    e.mem.set_u32(display + 0x18, parent);
                    put_vtable_at(e, 0x7000_2000, &[(0xe4, PARENT_REMOVE)]);
                    e.mem.set_u32(parent, 0x7000_2000);
                    e.register(PARENT_REMOVE, |e, a| {
                        e.mem.set_u32(a[2], 0x4444);
                        Ret::default()
                    });
                }
            }
            e.map(EMPTY_FIXED_STRING, 4);
            e.set_global(EMPTY_FIXED_STRING, 0u32);
            e.register(INTERLOCKED_DECREMENT, |_, _| answer(1));
            vec![this]
        })
        .run()
        .assert_same();
    }

    const LIST_DESTRUCT: u32 = 0x00b4_df30;

    #[test]
    fn damage_impacts_are_emptied() {
        // 0: empty; 1: one item; 2: an item and a following node; 3: a node only.
        Diff::new(entry!(0x00c7_0bd0, cc::fn_00c70bd0(Ctl)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                e.register(INTERLOCKED_DECREMENT, |_, _| answer(1));
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(LIST_DESTRUCT, nothing);
                let this = controller(e);
                let case = c.word(0);
                if case != 0 && case != 3 {
                    let item = e.mem.alloc(0x10);
                    e.mem.set_u32(item, 0x4000);
                    e.mem.set_u32(this + 0x648, item);
                }
                if case == 2 || case == 3 {
                    let moved = e.mem.alloc(0x10);
                    e.mem.set_u32(moved, 0x5000);
                    let node = e.mem.alloc(0x10);
                    e.mem.set_u32(node, moved);
                    e.mem.set_u32(node + 4, 0);
                    e.mem.set_u32(this + 0x64c, node);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn frees_both_word_arrays() {
        // 0: both with a positive capacity; 1: the flags words are negative.
        Diff::new(entry!(0x00c7_1120, cc::fn_00c71120(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let allocator = e.mem.alloc(0x40);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x10, FREE_SLOT);
                e.mem.set_u32(allocator, table);
                route_memory(e, router);
                e.register(FREE_SLOT, nothing);
                let this = e.mem.alloc(0x20);
                for (offset, words) in [(4u32, 2u32), (0x10, 3)] {
                    let data = e.mem.alloc(0x30);
                    e.mem.set_u32(this + offset, data);
                    e.mem.set_u32(this + offset + 4, words);
                    let capacity = if c.word(0) == 0 { 4 } else { 0x8000_0004 };
                    e.mem.set_u32(this + offset + 8, capacity);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    const PHANTOM_LINEAR_CAST: u32 = 0x00c9_eba0;
    const ALL_COLLECTOR_SORT_HITS: u32 = 0x00ca_bad0;
    const ALL_COLLECTOR_DESTRUCT: u32 = 0x0062_11b0;
    const VTABLE_ALL_CD_POINT_COLLECTOR: u32 = 0x0104_da28;
    const CAST_TOLERANCE: u32 = 0x0104_da4c;
    const LISTENER_SLOT: u32 = 0x7000_0008;

    #[test]
    fn projectile_moves_and_collects() {
        // 0: no flag (put it there); 1: the phantom casts without a hit; 2: two hits.
        Diff::new(entry!(
            0x00c7_2250,
            cc::bhk_character_controller_move_as_projectile(Ctl, f32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::F32])
        .setup(|e, c| {
            e.map(COLLECTOR_FAR, 4);
            e.set_global(COLLECTOR_FAR, 0x7f7f_ffeeu32);
            e.map(CAST_TOLERANCE, 4);
            e.set_global(CAST_TOLERANCE, 0.001f32.to_bits());
            let this = controller(e);
            for lane in 0..4u32 {
                e.mem.set_f32(this + 0x4f0 + 4 * lane, 0.5 + lane as f32);
            }
            put_vtable_at(e, 0x7000_4000, &[(0x98, UN_MARK_SLOT), (8, LISTENER_SLOT)]);
            e.mem.set_u32(this + 0x410, 0x7000_4000);
            put_vtable_at(
                e,
                0x7000_5000,
                &[(0x94, UN_MARK_SLOT), (0x98, UN_MARK_SLOT)],
            );
            e.mem.set_u32(this, 0x7000_5000);
            e.register(UN_MARK_SLOT, nothing);
            e.register(LISTENER_SLOT, nothing);
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x594, phantom);
            let hk = e.mem.alloc(0x100);
            e.mem.set_u32(phantom + 8, hk);
            for word in 0..16u32 {
                e.mem.set_f32(hk + 0xb0 + 4 * word, 0.125 * word as f32);
            }
            let proxy = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, proxy);
            e.register(HKP_GET_POSITION, |_, _| answer(ZERO_VECTOR));
            e.register(HKP_SET_POSITION, nothing);
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
            }
            let case = c.word(0);
            e.mem
                .set_u32(this + 0x414, if case == 0 { 0 } else { 1 << 0x13 });
            let hits = if case == 2 { 2u32 } else { 0 };
            e.register_double(PHANTOM_LINEAR_CAST, move |e, a| {
                let collector = a[3];
                e.mem.set_u32(collector + 0x10, collector + 0x20);
                e.mem.set_i32(collector + 0x14, hits as i32);
                Ret::default()
            });
            e.register(ALL_COLLECTOR_SORT_HITS, nothing);
            e.register(ALL_COLLECTOR_DESTRUCT, nothing);
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    }

    const BODY_MATERIAL_SOURCE: u32 = 0x00c7_ffd0;
    const MATERIAL_SLOT: u32 = 0x7000_00e0;

    #[test]
    fn support_material_from_the_body() {
        // 0: the material is already 0xf (early return); 1: no body;
        // 2: key -1, the shape's layer; 3: a key, the source's slot, the callback blocks;
        // 4: a key, layer 0x11 (no source), the material is not stored;
        // 5: key -1, material 0xf (the 0x20000 flag).
        Diff::new(entry!(0x00c6_e980, cc::fn_00c6e980(Ctl, u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, c| {
                let case = c.word(0);
                let this = controller(e);
                let info = e.mem.alloc(0x60);
                e.mem.set_u32(
                    this + 0x434,
                    if case == 0 {
                        0xf
                    } else if case == 4 {
                        0x10
                    } else {
                        0x24
                    },
                );
                e.mem
                    .set_u32(this + 0x414, if case >= 5 { 0x1_0000 } else { 0 });
                e.map(ZERO_VECTOR, 0x10);
                for lane in 0..4u32 {
                    e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
                }
                e.map(LAYER_CALLBACK, 4);
                if case == 0 {
                    e.set_global(LAYER_CALLBACK, 0u32);
                    return vec![this, info];
                }
                let callback = if case == 3 { CALLBACK } else { 0 };
                e.set_global(LAYER_CALLBACK, callback);
                if callback != 0 {
                    e.register_double(CALLBACK, |_, _| answer(1));
                }
                if case == 1 {
                    return vec![this, info];
                }
                let root = e.mem.alloc(0x300);
                e.mem.set_u32(info + 0x48, root);
                e.mem.set_u32(root + 0x1c, if case == 4 { 0x11 } else { 3 });
                e.mem.set_u8(root + 0x18, 1);
                e.mem.set_u8(root + 0x10, 0);
                e.mem.set_u32(root + 0x1b0, 0x1111);
                let shape = e.mem.alloc(0x10);
                e.mem.set_u32(root, shape);
                let hk = e.mem.alloc(0x20);
                e.mem.set_u32(shape + 8, hk);
                e.mem.set_u32(hk + 0x10, if case == 5 { 0xf } else { 0x7 });
                e.mem.set_u32(
                    info + 0x4c,
                    if case == 2 || case == 5 {
                        0xffff_ffff
                    } else {
                        5
                    },
                );
                if case == 3 {
                    let source = e.mem.alloc(0x20);
                    e.register_double(BODY_MATERIAL_SOURCE, move |_, _| answer(source));
                    put_vtable_at(e, 0x7000_6000, &[(0xe0, MATERIAL_SLOT)]);
                    e.mem.set_u32(source, 0x7000_6000);
                    e.register(MATERIAL_SLOT, |_, _| answer(2));
                } else {
                    e.register(BODY_MATERIAL_SOURCE, nothing);
                }
                vec![this, info]
            })
            .run()
            .assert_same();
    }

    const RAY_FILTER_INFO: u32 = 0x0070_c440;
    const VTABLE_CLOSEST_RAY_HIT_COLLECTOR: u32 = 0x0103_4ec4;
    const PROBE_DEPTH: u32 = 0x0104_f2f0;
    const CAST_SLOT: u32 = 0x7000_00c8;

    #[test]
    fn ground_probe_casts_a_ray() {
        // 0: no hit; 1: a hit (the z is raised by what is left of the depth).
        Diff::new(entry!(0x00c6_e680, cc::fn_00c6e680(Ctl, u32, Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3]), Input::Word])
            .setup(|e, c| {
                let hit = c.word(0) != 0;
                e.map(PROBE_DEPTH, 8);
                e.set_global(PROBE_DEPTH, 25.0f64);
                e.map(ZERO_VECTOR, 0x10);
                for lane in 0..4u32 {
                    e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
                }
                let this = controller(e);
                for i in 0..4u32 {
                    for lane in 0..4u32 {
                        e.mem.set_f32(
                            this + 0x5b0 + 0x10 * i + 4 * lane,
                            (i * 4 + lane) as f32 * 0.5,
                        );
                    }
                }
                let proxy = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, proxy);
                let phantom = e.mem.alloc(0x20);
                e.mem.set_u32(proxy + 0x30, phantom);
                let world = e.mem.alloc(0x400);
                e.mem.set_u32(phantom + 8, world);
                let caster = e.mem.alloc(0x40);
                e.mem.set_u32(world + 0x350, caster);
                let cast_table = e.mem.alloc(0x100);
                e.mem.set_u32(cast_table + 0xc8, CAST_SLOT);
                e.mem.set_u32(caster, cast_table);
                e.register_double(CAST_SLOT, move |e, a| {
                    if hit {
                        e.mem.set_f32(a[1] + 0xd0, 0.5);
                        answer(1)
                    } else {
                        answer(0)
                    }
                });
                e.register(RAY_FILTER_INFO, |e, a| {
                    e.mem.set_u32(a[1], 0x1234);
                    Ret::default()
                });
                let out = e.mem.alloc(0x10);
                vec![this, c.word(1), out]
            })
            .run()
            .assert_same();
    }

    const THIRTY_ONE: u32 = 0x0103_5828;
    const FLOAT_HUNDRED: u32 = 0x0101_6410;
    const FILTER_COUNTER: u32 = 0x011b_0808;
    const STATE_MANAGER_CONSTRUCT: u32 = 0x00cb_c460;
    const STATE_REGISTER: u32 = 0x00cb_c4e0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const STATE_CONSTRUCT_0: u32 = 0x00cd_47e0;
    const STATE_CONSTRUCT_5: u32 = 0x00cd_44c0;
    const STATE_CONSTRUCT_1: u32 = 0x00cd_4260;
    const STATE_CONSTRUCT_2: u32 = 0x00cd_3f90;
    const STATE_CONSTRUCT_6: u32 = 0x00cd_3c90;

    #[test]
    fn cinfo_construction_with_and_without_states() {
        // 0: without the states; 1: with them (the manager is made); 2: the manager exists.
        Diff::new(entry!(0x00c6_da50, cc::fn_00c6da50(Ptr, u8) -> Ptr))
            .hk()
            .inputs(&[Input::Word, Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let case = c.word(1);
                for (address, value) in [
                    (FLOAT_ZERO, 0u32),
                    (FLOAT_ONE, 1.0f32.to_bits()),
                    (FLOAT_TENTH, 0.1f32.to_bits()),
                    (FLOAT_TWENTIETH, 0.05f32.to_bits()),
                    (FLOAT_TEN, 10.0f32.to_bits()),
                    (FLOAT_HALF_PI, std::f32::consts::FRAC_PI_2.to_bits()),
                    (COLLECTOR_FAR, 0x7f7f_ffee),
                ] {
                    e.map(address, 4);
                    e.set_global(address, value);
                }
                e.map(INVERSE_SCALE, 4);
                e.set_global(INVERSE_SCALE, 2.0f32);
                e.map(THIRTY_ONE, 8);
                e.set_global(THIRTY_ONE, 31.0f64);
                e.map(FLOAT_HUNDRED, 4);
                e.set_global(FLOAT_HUNDRED, 100.0f32);
                e.map(FILTER_COUNTER, 4);
                e.set_global(FILTER_COUNTER, 0xffffu32);
                e.map(STATIC_REFERENCED_OBJECT, 4);
                if case == 2 {
                    e.set_global(STATIC_REFERENCED_OBJECT, 0x7100u32);
                }
                put_vtable_at(e, 0x7003_0000, &[(4, ALLOC_SLOT)]);
                let allocator = e.mem.alloc(0x40);
                e.mem.set_u32(allocator, 0x7003_0000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                route_memory(e, router);
                e.register(ALLOC_SLOT, |e, a| answer(e.mem.alloc(a[1])));
                e.register(STATE_MANAGER_CONSTRUCT, |_, a| answer(a[0]));
                for construct in [
                    STATE_CONSTRUCT_0,
                    STATE_CONSTRUCT_5,
                    STATE_CONSTRUCT_1,
                    STATE_CONSTRUCT_2,
                    STATE_CONSTRUCT_6,
                ] {
                    e.register(construct, |_, a| answer(a[0]));
                }
                for call in [STATE_REGISTER, REMOVE_REFERENCE, ADD_REFERENCE] {
                    e.register(call, nothing);
                }
                let info = e.mem.alloc(0xc0);
                e.mem.set_u32(info + 0xa4, 0x7200);
                vec![info, u32::from(case != 0)]
            })
            .run()
            .assert_same();
    }

    const SET_PROXY_CINFO: u32 = 0x00ca_bfd0;

    #[test]
    fn cinfo_is_created_once() {
        // 0: it exists; 1: missing with a proxy; 2: missing without one;
        // 3: the allocation fails.
        Diff::new(entry!(0x00c6_df60, cc::fn_00c6df60(Ptr, Ptr) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
            .setup(|e, c| {
                let case = c.word(0);
                for (address, value) in [
                    (FLOAT_ZERO, 0u32),
                    (FLOAT_ONE, 1.0f32.to_bits()),
                    (FLOAT_TENTH, 0.1f32.to_bits()),
                    (FLOAT_TWENTIETH, 0.05f32.to_bits()),
                    (FLOAT_TEN, 10.0f32.to_bits()),
                    (FLOAT_HALF_PI, std::f32::consts::FRAC_PI_2.to_bits()),
                    (COLLECTOR_FAR, 0x7f7f_ffee),
                ] {
                    e.map(address, 4);
                    e.set_global(address, value);
                }
                e.map(INVERSE_SCALE, 4);
                e.set_global(INVERSE_SCALE, 2.0f32);
                e.map(THIRTY_ONE, 8);
                e.set_global(THIRTY_ONE, 31.0f64);
                e.map(FLOAT_HUNDRED, 4);
                e.set_global(FLOAT_HUNDRED, 100.0f32);
                e.map(FILTER_COUNTER, 4);
                e.set_global(FILTER_COUNTER, 0xffffu32);
                e.map(STATIC_REFERENCED_OBJECT, 4);
                put_vtable_at(e, 0x7003_0000, &[(4, ALLOC_SLOT)]);
                let allocator = e.mem.alloc(0x40);
                e.mem.set_u32(allocator, 0x7003_0000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                route_memory(e, router);
                if case == 3 {
                    e.register(ALLOC_SLOT, |_, _| answer(0));
                } else {
                    e.register(ALLOC_SLOT, |e, a| answer(e.mem.alloc(a[1])));
                }
                e.register(STATE_MANAGER_CONSTRUCT, |_, a| answer(a[0]));
                for construct in [
                    STATE_CONSTRUCT_0,
                    STATE_CONSTRUCT_5,
                    STATE_CONSTRUCT_1,
                    STATE_CONSTRUCT_2,
                    STATE_CONSTRUCT_6,
                ] {
                    e.register(construct, |_, a| answer(a[0]));
                }
                for call in [
                    STATE_REGISTER,
                    REMOVE_REFERENCE,
                    ADD_REFERENCE,
                    SET_PROXY_CINFO,
                ] {
                    e.register(call, nothing);
                }
                let this = e.mem.alloc(0x40);
                if case == 0 {
                    e.mem.set_u32(this + 0xc, 0x6000);
                }
                if case == 1 || case == 3 {
                    e.mem.set_u32(this + 8, 0x1234);
                }
                let created = e.mem.alloc(4);
                vec![this, created]
            })
            .run()
            .assert_same();
    }

    const GET_HK_POSITION: u32 = 0x0062_1a40;
    const SHAPE_TYPE_SLOT: u32 = 0x7000_00d0;

    #[test]
    fn shape_type_switches() {
        // 0: the same type; 1: type 2; 2: no shape; 3: switches; 4: displayed.
        Diff::new(entry!(
            0x00c7_0830,
            cc::bhk_character_controller_set_shape_type(Ctl, i32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Word])
        .setup(|e, c| {
            let case = c.word(0);
            let this = controller(e);
            e.mem.set_i32(this + 0x59c, if case == 0 { 1 } else { 0 });
            if case != 2 {
                for slot in 0..2u32 {
                    e.mem.set_u32(this + 0x5a4 + 4 * slot, 0x8000 + slot);
                }
            }
            e.mem
                .set_u32(this + 0x414, if case == 4 { 0x8000 } else { 0 });
            e.register(GET_HK_POSITION, |_, _| answer(0x9000));
            put_vtable_at(e, 0x7000_7000, &[(0xd0, SHAPE_TYPE_SLOT)]);
            e.register(SHAPE_TYPE_SLOT, nothing);
            e.mem.set_u32(this, 0x7000_7000);
            let shape_type = if case == 1 { 2 } else { 1 };
            vec![this, shape_type]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn size_sets_the_destination_radius() {
        // 0: flag bit 0 (nothing); 1: a plain size; 2: a pending shape type;
        // 3: the radius already there.
        Diff::new(entry!(
            0x00c7_08a0,
            cc::bhk_character_controller_set_size(Ctl, f32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
        .setup(|e, c| {
            let case = c.word(0);
            e.map(HALF, 8);
            e.set_global(HALF, 0.5f64);
            let this = controller(e);
            e.mem.set_u32(this + 0x414, u32::from(case == 0));
            e.mem.set_f32(this + 0x5f4, 4.0);
            e.mem.set_f32(this + 0x5f0, 1.5);
            e.mem
                .set_f32(this + 0x5f8, if case == 3 { c.f32(1) } else { 100.0 });
            e.mem.set_i32(this + 0x5a0, if case == 2 { 2 } else { 3 });
            e.mem.set_i32(this + 0x59c, 1);
            e.mem.set_u32(this + 0x5a4, 0x8000);
            e.register(GET_HK_POSITION, |_, _| answer(0x9000));
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    }

    const PROXY_LEAVE_WORLD: u32 = 0x00ca_c680;
    const HUNDREDTH: u32 = 0x0101_6408;
    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;
    const SET_DEBUG_OBJECT_COLOR: u32 = 0x00c6_8e30;
    const DEBUG_ALPHA: u32 = 0x010c_44ac;
    const WORLD_SLOT: u32 = 0x7000_009c;
    const LEAVE_SLOT: u32 = 0x7000_00a0;

    #[test]
    fn world_moves_the_phantom() {
        // 0: the same world; 1: leaving for no world; 2: a new world, sizing;
        // 3: a new world with the sizing flag.
        Diff::new(entry!(
            0x00c7_0c90,
            cc::bhk_character_controller_set_world(Ctl, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
        .setup(|e, c| {
            let case = c.word(0);
            e.map(INVERSE_SCALE, 4);
            e.set_global(INVERSE_SCALE, 2.0f32);
            e.map(HUNDREDTH, 8);
            e.set_global(HUNDREDTH, 0.01f64);
            e.map(HALF, 8);
            e.set_global(HALF, 0.5f64);
            e.map(DEBUG_ALPHA, 4);
            e.set_global(DEBUG_ALPHA, 0.75f32.to_bits());
            let this = controller(e);
            e.mem
                .set_u32(this + 0x414, if case == 3 { 1 << 20 } else { 0 });
            e.mem.set_f32(this + 0x5f4, 4.0);
            e.mem.set_f32(this + 0x5f0, 1.5);
            e.mem.set_f32(this + 0x5f8, 100.0);
            e.mem.set_i32(this + 0x5a0, 3);
            let proxy = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, proxy);
            let part = e.mem.alloc(0x10);
            e.mem.set_u32(part + 4, 0xffff_ffff);
            e.register_double(PROXY_PART_74, move |_, _| answer(part));
            let phantom = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x594, phantom);
            e.mem.set_u32(proxy + 0x30, phantom);
            let world = e.mem.alloc(0x400);
            e.mem.set_u32(phantom + 8, world);
            e.mem.set_u32(world + 0x350, 0x9000);
            put_vtable_at(e, 0x7004_0000, &[(0x9c, WORLD_SLOT), (0xa0, LEAVE_SLOT)]);
            e.mem.set_u32(phantom, 0x7004_0000);
            let collision_box = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x598, collision_box);
            e.mem.set_u32(collision_box, 0x7004_0000);
            e.register(WORLD_SLOT, nothing);
            e.register(LEAVE_SLOT, nothing);
            e.register(PROXY_LEAVE_WORLD, nothing);
            e.register(RGB_FROM_FLOATS, |_, _| answer(0x00ff_00ff));
            e.register(SET_DEBUG_OBJECT_COLOR, nothing);
            let new_world = match case {
                0 => 0x9000,
                1 => 0,
                _ => 0x9100,
            };
            vec![this, new_world]
        })
        .run()
        .assert_same();
    }

    const FIVE: u32 = 0x0102_0998;
    const MOVE_SLOT: u32 = 0x7000_00c8;

    #[test]
    fn change_size_steps_the_capsule() {
        // 0: eSize != 2; 1: no capsule, the radius differs; 2: no capsule, equal, a
        // pending type; 3: capsule, destination below; 4: capsule, far below;
        // 5: capsule, destination above; 6: capsule, far above with the flag.
        Diff::new(entry!(
            0x00c7_0940,
            cc::bhk_character_controller_change_size(Ctl, f32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::F32])
        .setup(|e, c| {
            let case = c.word(0);
            e.map(FIVE, 8);
            e.set_global(FIVE, 5.0f64);
            e.map(FLOAT_HUNDRED, 4);
            e.set_global(FLOAT_HUNDRED, 100.0f32);
            e.map(DEFAULT_RADIUS, 4);
            e.set_global(DEFAULT_RADIUS, 0.1f32);
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
            }
            let this = controller(e);
            e.mem.set_u32(this + 0x600, if case == 0 { 1 } else { 2 });
            e.mem
                .set_u32(this + 0x414, if case == 6 { 1 << 20 } else { 0 });
            e.mem
                .set_f32(this + 0x5f0, if case == 2 { 5.0 } else { 2.0 });
            e.mem.set_f32(
                this + 0x5f8,
                match case {
                    0 | 1 | 2 => 5.0,
                    3 => 1.0,
                    4 => -10.0,
                    5 => 3.0,
                    _ => 2.5,
                },
            );
            e.mem.set_i32(this + 0x5a0, if case == 2 { 3 } else { 2 });
            if case >= 3 {
                let shape = e.mem.alloc(0x10);
                e.mem.set_u32(this + 0x5a4, shape);
                let capsule = e.mem.alloc(0x20);
                e.register_double(IS_KIND_OF, move |_, _| answer(capsule));
                let hk = e.mem.alloc(0x40);
                e.mem.set_u32(capsule + 8, hk);
                e.mem.set_f32(hk + 0x10, 2.0);
                for lane in 0..4u32 {
                    e.mem.set_f32(hk + 0x20 + 4 * lane, 1.0);
                    e.mem.set_f32(hk + 0x30 + 4 * lane, 3.0);
                }
            } else {
                e.register(IS_KIND_OF, |_, _| answer(0));
            }
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn move_immobile_moves_or_changes_size() {
        // 0: state 2 with the flag (the move); 1: state 3 with the flag (change size);
        // 2: no flag (change size).
        Diff::new(entry!(
            0x00c7_0b60,
            cc::bhk_character_controller_move_immobile(Ctl, Ptr, u8)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, c| {
            let case = c.word(0);
            let this = controller(e);
            e.mem.set_u32(this + 0x600, 1);
            let params = e.mem.alloc(0x20);
            e.mem.set_f32(params, 0.5);
            e.mem
                .set_u32(this + 0x3e0 + 0x10, if case == 0 { 2 } else { 3 });
            e.register(GET_STATE, |e, a| answer(e.mem.u32(a[0])));
            e.map(POINT_DEFAULT, 12);
            for lane in 0..3u32 {
                e.mem.set_u32(POINT_DEFAULT + 4 * lane, 0x4000 + lane);
            }
            put_vtable_at(e, 0x7000_8000, &[(0xc8, MOVE_SLOT)]);
            e.register(MOVE_SLOT, nothing);
            e.mem.set_u32(this, 0x7000_8000);
            vec![this, params, u32::from(case != 2)]
        })
        .run()
        .assert_same();
    }

    const VTABLE_CONTROLLER: u32 = 0x010c_49c4;
    const PROXY_LISTENER_REMOVE: u32 = 0x00ca_d6f0;
    const EH_VECTOR_DESTRUCTOR: u32 = 0x00ec_5fce;
    const CONTEXT_DESTRUCT: u32 = 0x00ca_95e0;
    const FREE_SLOT_16: u32 = 0x7000_0010;

    #[test]
    fn controller_destructor_body() {
        // 0: not in a world; 1: in one (the listener is removed).
        Diff::new(entry!(0x00c7_05c0, cc::fn_00c705c0(Ctl)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let case = c.word(0);
                let this = controller(e);
                e.mem.set_u32(this + 0x640, 0xffff_ffff);
                let manifold = e.mem.alloc(0x100);
                e.mem.set_u32(this + 0x63c, manifold);
                e.mem.set_u32(this + 0x640, 2);
                e.mem.set_u32(this + 0x644, 2);
                e.mem.set_u32(this + 0x60c, 0x1111);
                e.mem.set_u32(this + 0x630, 0x2222);
                e.mem.set_u32(this + 0x638, 0x3333);
                e.mem.set_u32(this + 0x5a4, 0x4444);
                let collision_box = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x598, collision_box);
                let box_phantom = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x594, box_phantom);
                // The vtables the destructor writes and then calls through.
                put_vtable_at(e, VTABLE_CONTROLLER, &[(0x98, UN_MARK_SLOT)]);
                e.register(UN_MARK_SLOT, nothing);
                let proxy = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, proxy);
                let phantom = e.mem.alloc(0x40);
                e.mem.set_u32(proxy + 0x30, phantom);
                let world = e.mem.alloc(0x400);
                e.mem
                    .set_u32(phantom + 8, if case == 1 { world } else { 0 });
                e.mem.set_u32(world + 0x350, 0x9000);
                e.register(PROXY_LISTENER_REMOVE, nothing);
                e.register(LIST_DESTRUCT, nothing);
                put_vtable_at(e, 0x7005_0000, &[(0x10, FREE_SLOT_16)]);
                let allocator = e.mem.alloc(0x40);
                e.mem.set_u32(allocator, 0x7005_0000);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                route_memory(e, router);
                e.register(FREE_SLOT_16, nothing);
                e.register(INTERLOCKED_DECREMENT, |_, _| answer(1));
                e.register(EH_VECTOR_DESTRUCTOR, nothing);
                e.register(CONTEXT_DESTRUCT, nothing);
                e.register(CHARACTER_PROXY_DESTRUCT, nothing);
                e.register(REMOVE_REFERENCE, nothing);
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// The controller with only what the destructor needs when all its members are null.
    fn bare_controller(e: &mut Engine) -> u32 {
        let this = controller(e);
        e.mem.set_u32(this + 0x644, 0x8000_0000);
        let proxy = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, proxy);
        let phantom = e.mem.alloc(0x20);
        e.mem.set_u32(proxy + 0x30, phantom);
        put_vtable_at(e, 0x7005_0000, &[(0x10, FREE_SLOT_16)]);
        let allocator = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, 0x7005_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        route_memory(e, router);
        e.register(FREE_SLOT_16, nothing);
        for call in [
            LIST_DESTRUCT,
            EH_VECTOR_DESTRUCTOR,
            CONTEXT_DESTRUCT,
            CHARACTER_PROXY_DESTRUCT,
            MEMORY_DEALLOCATE,
        ] {
            e.register(call, nothing);
        }
        this
    }

    #[test]
    fn controller_deleting_destructor() {
        Diff::new(entry!(0x00c7_0c60, cc::fn_00c70c60(Ctl, u8) -> Ctl))
            .hk()
            .inputs(&[Input::Word, Input::Flag])
            .setup(|e, c| {
                let this = bare_controller(e);
                vec![this, c.word(1)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn listener_thunk_deletes_through_the_destructor() {
        Diff::new(entry!(0x00c7_0810, cc::fn_00c70810(Ptr, u8) -> Ptr))
            .hk()
            .inputs(&[Input::Word, Input::Flag])
            .setup(|e, c| {
                let this = bare_controller(e);
                vec![this + 0x410, c.word(1)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn context_thunk_deletes_through_the_destructor() {
        Diff::new(entry!(0x00c7_0820, cc::fn_00c70820(Ptr, u8) -> Ptr))
            .hk()
            .inputs(&[Input::Word, Input::Flag])
            .setup(|e, c| {
                let this = bare_controller(e);
                vec![this + 0x3e0, c.word(1)]
            })
            .run()
            .assert_same();
    }

    const RING_X: u32 = 0x011b_0154;
    const RING_Y: u32 = 0x011b_0174;
    const TENTH: u32 = 0x0101_ffa0;
    const SHAPE_FROM_VERTICES: u32 = 0x00cd_7f50;
    const ALLOC_SLOT_12: u32 = 0x7000_000c;
    const MEMCPY: u32 = 0x00ec_44d0;

    #[test]
    fn capsule_shape_from_rings() {
        Diff::new(entry!(
            0x00c7_0de0,
            cc::fn_00c70de0(Ptr, Ptr, f32, f32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word, Input::F32, Input::F32])
        .setup(|e, c| {
            e.map(INVERSE_SCALE, 4);
            e.set_global(INVERSE_SCALE, 2.0f32);
            e.map(RING_X, 0x20);
            e.map(RING_Y, 0x20);
            for i in 0..8u32 {
                e.mem.set_f32(RING_X + 4 * i, i as f32 * 0.125);
                e.mem.set_f32(RING_Y + 4 * i, 1.0 - 0.125 * i as f32);
            }
            e.map(TENTH, 8);
            e.set_global(TENTH, 0.1f64);
            e.map(HALF, 8);
            e.set_global(HALF, 0.5f64);
            let upper = e.mem.alloc(0x10);
            let lower = e.mem.alloc(0x10);
            for lane in 0..4u32 {
                e.mem.set_f32(upper + 4 * lane, 1.0 + lane as f32);
                e.mem.set_f32(lower + 4 * lane, -1.0 + lane as f32);
            }
            put_vtable_at(
                e,
                0x7006_0000,
                &[(0xc, ALLOC_SLOT_12), (0x10, FREE_SLOT_16)],
            );
            let allocator = e.mem.alloc(0x40);
            e.mem.set_u32(allocator, 0x7006_0000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
            e.register(ALLOC_SLOT_12, |e, a| {
                e.mem.set_u32(a[1], 0x400);
                answer(e.mem.alloc(0x400))
            });
            e.register(FREE_SLOT_16, nothing);
            e.register(MEMCPY, nothing);
            e.register(SHAPE_FROM_VERTICES, |_, _| answer(0x7777));
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            vec![upper, lower, c.f32(2).to_bits(), c.f32(3).to_bits()]
        })
        .run()
        .assert_same();
    }

    const MAX_PUSH_MASS: u32 = 0x011b_0128;
    const FLOAT_THREE: u32 = 0x0101_7718;
    const IMPULSE_DEFAULT: u32 = 0x0101_62c0;
    const RATIO_LIMIT: u32 = 0x0101_7b70;
    const HEIGHT_FRACTION: u32 = 0x0106_b9e8;
    const FLOAT_HALF: u32 = 0x0101_6248;

    #[test]
    fn object_interaction_callback() {
        // 0: no mass (the impulse is zeroed); 1: motion type 6 (factor 0);
        // 2: type 10 with a tiny mass (the ratio caps the factor) and a bumped body;
        // 3: type 0xE, flags 8, a high event point (the impulse is normalized);
        // 4: a mass at the limit.
        Diff::new(entry!(
            0x00c6_f280,
            cc::bhk_character_controller_object_interaction_callback(Ptr, u32, Ptr, Ptr)
        ))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Word,
            Input::Word,
            Input::Word,
        ])
        .setup(|e, c| {
            let case = c.word(0);
            e.map(HALF, 8);
            e.set_global(HALF, 0.5f64);
            e.map(RATIO_LIMIT, 8);
            e.set_global(RATIO_LIMIT, 1000.0f64);
            e.map(HEIGHT_FRACTION, 8);
            e.set_global(HEIGHT_FRACTION, 0.9f64);
            for (address, bits) in [
                (MAX_PUSH_MASS, 95.0f32.to_bits()),
                (FLOAT_TENTH, 0.1f32.to_bits()),
                (FLOAT_THREE, 3.0f32.to_bits()),
                (IMPULSE_DEFAULT, 2.0f32.to_bits()),
                (FLOAT_ZERO, 0.0f32.to_bits()),
                (FLOAT_HALF, 0.5f32.to_bits()),
            ] {
                e.map(address, 4);
                e.set_global(address, bits);
            }
            e.map(ZERO_VECTOR, 0x10);
            let controller = controller(e);
            let listener = controller + 0x410;
            e.mem
                .set_u32(controller + 0x414, if case == 3 { 1 << 3 } else { 0 });
            e.mem.set_f32(controller + 0x5f4, 10.0);
            e.mem.set_f32(
                controller + 0x634,
                if matches!(case, 2 | 4) { 0.0 } else { 100.0 },
            );
            if matches!(case, 2 | 4) {
                e.mem.set_u32(controller + 0x630, 0x9999);
            }
            for lane in 0..4u32 {
                e.mem
                    .set_f32(controller + 0x4f0 + 4 * lane, f32::from(lane == 0));
            }
            let phantom = e.mem.alloc(0x20);
            e.mem.set_u32(controller + 0x594, phantom);
            let hk = e.mem.alloc(0x100);
            e.mem.set_u32(phantom + 8, hk);
            let event = e.mem.alloc(0x40);
            let body = e.mem.alloc(0x100);
            e.mem.set_u32(event + 0x30, body);
            e.mem.set_u32(
                body + 0x2c,
                match case {
                    1 => 6,
                    2 => 10,
                    3 => 0xe,
                    _ => 0,
                },
            );
            e.mem
                .set_f32(event + 8, if case == 3 { 100.0 } else { 1.0 });
            let impulse = e.mem.alloc(0x10);
            for (lane, value) in [3.0f32, 4.0, 0.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(impulse + 4 * lane as u32, value);
            }
            let mass = match case {
                0 => 0.0f32,
                2 => 0.001,
                4 => 95.0,
                _ => 50.0,
            };
            e.register_double(GET_MASS, move |_, _| Ret {
                st0: f64::from(mass),
                ..Ret::default()
            });
            e.register(ADD_REFERENCE, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            vec![listener, 0, event, impulse]
        })
        .run()
        .assert_same();
    }

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const TRIANGLE_PREPARE: u32 = 0x00cd_72a0;
    const CAPSULE_VS_TRIANGLE: u32 = 0x00cd_6520;
    const RECORD_SUPPORT_HEIGHT: u32 = 0x00c6_c720;
    const DOUBLE_THREE: u32 = 0x0102_1928;
    const RAY_SLOT: u32 = 0x7007_0020;
    const TRIANGLE_SLOT: u32 = 0x7007_0014;
    const LAYER_CALLBACK_FN: u32 = 0x7007_3000;

    /// A collidable at `base + 0x20` whose owner is `base`: its shape word, its type byte
    /// and the owner offset. Answers (collidable, owner).
    fn collidable(e: &mut Engine, shape: u32, kind: u8) -> (u32, u32) {
        let base = e.mem.alloc(0x200);
        let collidable = base + 0x20;
        e.mem.set_u32(collidable, shape);
        e.mem.set_u8(collidable + 0x10, 0x20);
        e.mem.set_u8(collidable + 0x18, kind);
        (collidable, base)
    }

    #[test]
    fn step_contact_decides() {
        // 0: no body; 1: the terrain's layer callback lets it through; 2: a shape key,
        // the callback refuses (a lying controller records); 3: lying, a capsule, the
        // triangle distances pass (records, the first foot nearer); 4: lying, no capsule,
        // the rise is above a third (refused from the foot); 5: not lying, above a third;
        // 6: lying, a triangle that misses; 7: a ray that misses; 8: a ray that hits a
        // refused layer; 9: a ray that hits a layer the filter lets through.
        Diff::new(entry!(
            0x00c6_eb00,
            cc::bhk_character_controller_is_step(Ctl, Ptr) -> bool
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            let case = c.word(0);
            for (address, bits) in [
                (FLOAT_ZERO, 0u32),
                (FLOAT_THREE, 3.0f32.to_bits()),
                (FLOAT_HALF, 0.5f32.to_bits()),
                (FLOAT_TWENTIETH, 0.05f32.to_bits()),
            ] {
                e.map(address, 4);
                e.set_global(address, bits);
            }
            for (address, value) in [(HALF, 0.5f64), (MINUS_ONE, -1.0), (DOUBLE_THREE, 3.0)] {
                e.map(address, 8);
                e.set_global(address, value);
            }
            e.map(ZERO_VECTOR, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
            }
            e.map(LAYER_CALLBACK, 4);
            e.set_global(LAYER_CALLBACK, 0u32);
            e.register(SHAPE_LAYER, |_, _| answer(9));
            e.register(LAYER_CALLBACK_FN, |_, _| answer(1));
            e.register(RECORD_SUPPORT_HEIGHT, nothing);
            e.register(SET_TRANSFORMED_INVERSE_POS, nothing);
            e.register(TRIANGLE_PREPARE, nothing);
            let passes = matches!(case, 3);
            e.register_double(CAPSULE_VS_TRIANGLE, move |e, a| {
                let value = if passes { 1.0f32 } else { -1.0 };
                e.mem.set_f32(a[7] + 0x1c, value);
                e.mem.set_f32(a[7] + 0x3c, value);
                Ret::default()
            });
            let hits = matches!(case, 8 | 9);
            e.register_double(RAY_SLOT, move |e, a| {
                if hits {
                    e.mem.set_f32(a[2] + 0x10, 0.5);
                    e.mem.set_u32(a[2] + 0x20, 0x42);
                    e.mem.set_u32(a[2] + 0x24, u32::MAX);
                }
                Ret::default()
            });
            let this = controller(e);
            e.mem.set_f32(this + 0x470, 0.5);
            e.mem.set_f32(this + 0x474, 2.0);
            e.mem.set_f32(this + 0x5f0, 1.5);
            e.mem.set_f32(this + 0x5f4, 4.0);
            let position_phantom = e.mem.alloc(0x120);
            e.mem.set_u32(this + 0x594, position_phantom);
            let position_hk = e.mem.alloc(0x100);
            e.mem.set_u32(position_phantom + 8, position_hk);
            e.mem
                .set_u32(this + 0x414, u32::from(matches!(case, 2 | 3 | 4 | 6)));
            let point = e.mem.alloc(0x60);
            let contact_z = match case {
                4 | 5 => 1.0f32,
                6 => 0.3,
                3 => 0.6,
                _ => 0.1,
            };
            e.mem.set_f32(point + 8, contact_z);
            if case == 0 {
                let (a, _) = collidable(e, 0, 0);
                e.mem.set_u32(point + 0x20, a);
                let (b, _) = collidable(e, 0, 3);
                e.mem.set_u32(point + 0x48, b);
                return vec![this, point];
            }
            let shape = e.mem.alloc(0x120);
            put_vtable_at(e, 0x7007_1000, &[(0x20, RAY_SLOT)]);
            e.mem.set_u32(shape, 0x7007_1000);
            let container = matches!(case, 2 | 3 | 6);
            e.mem.set_u32(shape + 0xc, if container { 0x17 } else { 5 });
            let terrain = e.mem.alloc(0x20);
            e.mem.set_u32(shape + 8, terrain);
            e.mem.set_u32(terrain + 0x10, 7);
            let phantom_shape = e.mem.alloc(0x80);
            e.mem
                .set_u32(phantom_shape + 0xc, if case == 3 { 5 } else { 7 });
            e.mem.set_f32(phantom_shape + 0x10, 1.25);
            for lane in 0..4u32 {
                e.mem.set_f32(phantom_shape + 0x20 + 4 * lane, 0.0);
                e.mem.set_f32(phantom_shape + 0x30 + 4 * lane, 10.0);
            }
            let (collidable_a, phantom) = collidable(e, phantom_shape, 2);
            let (collidable_b, body) = collidable(e, shape, 1);
            e.mem.set_u32(point + 0x20, collidable_a);
            e.mem.set_u32(point + 0x48, collidable_b);
            e.mem
                .set_u32(point + 0x4c, if container { 5 } else { u32::MAX });
            if matches!(case, 1 | 2 | 8) {
                e.set_global(LAYER_CALLBACK, LAYER_CALLBACK_FN);
            }
            if container {
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x14, TRIANGLE_SLOT);
                e.mem.set_u32(shape + 0x10, table);
                let triangle = e.mem.alloc(0x100);
                e.register_double(TRIANGLE_SLOT, move |_, _| answer(triangle));
            }
            let _ = phantom;
            vec![this, point]
        })
        .run()
        .assert_same();
    }

    const HKP_GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
    const GET_HK_LINEAR_VELOCITY: u32 = 0x0080_7080;
    const X87_SQRT: u32 = 0x00ec_6040;
    const FLOAT_MIN: u32 = 0x0040_ebd0;
    const FLOAT_MAX: u32 = 0x0040_4010;
    const MODIFIER_TIME: u32 = 0x0101_3ea4;
    const ROT_MOD_TIME: u32 = 0x0101_df44;
    const PUSH_SCALE: u32 = 0x0109_c9e0;
    const LARGE_SIZE_BONUS: u32 = 0x0102_fc70;
    const DOT_BASE: u32 = 0x010c_7160;
    const SET_VELOCITY_MODIFIER: u32 = 0x00c6_d4d0;
    const ROT_MOD_DECAY: u32 = 0x0103_c7c8;

    #[test]
    fn character_callback_pushes_and_turns() {
        // 0: no other controller; 1: a higher priority; 2: flag 0x4000;
        // 3: pushes only (the other is not lying); 4: turns it, the side positive;
        // 5: turns it, the side not positive; 6: the clamp is 0; 7: eSize 2.
        Diff::new(entry!(
            0x00c6_f500,
            cc::bhk_character_controller_character_interaction_callback(Ptr, u32, Ptr, Ptr)
        ))
        .hk()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Word,
            Input::Word,
            Input::Word,
        ])
        .translation_calls_plainly(&[SET_VELOCITY_MODIFIER])
        .setup(|e, c| {
            let case = c.word(0);
            for (address, bits) in [
                (FLOAT_ZERO, 0u32),
                (FLOAT_THREE, 3.0f32.to_bits()),
                (FLOAT_HALF, 0.5f32.to_bits()),
                (MODIFIER_TIME, 0.01f32.to_bits()),
                (ROT_MOD_TIME, 0.2f32.to_bits()),
                (PUSH_SCALE, 20.0f32.to_bits()),
                (LARGE_SIZE_BONUS, 20.0f32.to_bits()),
                (DOT_BASE, 0.0f32.to_bits()),
                (ROT_MOD_DECAY, 0.05f32.to_bits()),
                (INVERSE_SCALE, 2.0f32.to_bits()),
            ] {
                e.map(address, 4);
                e.set_global(address, bits);
            }
            e.map(HALF, 8);
            e.set_global(HALF, 0.5f64);
            e.map(MINUS_ONE, 8);
            e.set_global(MINUS_ONE, -1.0f64);
            e.register(ADD_REFERENCE, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            e.register(HKP_GET_LINEAR_VELOCITY, nothing);
            let velocity_vector = e.mem.alloc(0x10);
            for (lane, value) in [-1.0f32, 0.0, 0.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(velocity_vector + 4 * lane as u32, value);
            }
            e.register_double(GET_HK_LINEAR_VELOCITY, move |_, _| answer(velocity_vector));
            let position = e.mem.alloc(0x10);
            let offset_y = if case == 4 { -1.0f32 } else { 1.0 };
            e.mem.set_f32(position, 1.0);
            e.mem.set_f32(position + 4, offset_y);
            e.register_double(GET_HK_POSITION, move |_, _| answer(position));
            e.register(COPY_POINT, |e, a| {
                for word in 0..4 {
                    let w = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, w);
                }
                answer(a[0])
            });
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            e.register(FLOAT_MIN, |_, a| {
                let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                Ret {
                    st0: f64::from(if second > first { first } else { second }),
                    ..Ret::default()
                }
            });
            e.register(FLOAT_MAX, |_, a| {
                let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                Ret {
                    st0: f64::from(if second < first { first } else { second }),
                    ..Ret::default()
                }
            });
            let this = controller(e);
            if case == 0 {
                e.mem.set_u32(this + 0x638, 0x1234);
            }
            let proxy = e.mem.alloc(0x100);
            let other = controller(e);
            e.mem
                .set_f32(other + 0x5f4, if case == 6 { 100.0 } else { 2.0 });
            for lane in 0..4u32 {
                e.mem
                    .set_f32(other + 0x4d0 + 4 * lane, f32::from(lane == 0));
                e.mem.set_f32(other + 0x580 + 4 * lane, 1.0 + lane as f32);
            }
            e.mem.set_u32(other + 0x590, 5);
            e.mem.set_u32(other + 0x604, 1);
            e.mem
                .set_u32(other + 0x414, u32::from(matches!(case, 4 | 5 | 6 | 7)));
            e.mem.set_u32(this + 0x604, if case == 1 { 0 } else { 5 });
            e.mem.set_u32(this + 0x600, if case == 7 { 2 } else { 0 });
            if case != 0 {
                e.mem.set_u32(proxy + 0xc0, other);
            }
            if case == 2 {
                e.mem.set_u32(other + 0x414, 0x4000);
            }
            let event = e.mem.alloc(0x40);
            for (lane, value) in [3.0f32, 4.0, 0.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(event + 0x10 + 4 * lane as u32, value);
            }
            vec![this + 0x410, 0, proxy, event]
        })
        .run()
        .assert_same();
    }

    const QUARTER: u32 = 0x0102_90b0;
    const THIRTY_TWO: u32 = 0x0102_f070;
    const RAY_CAST_SLOT: u32 = 0x7009_0020;

    #[test]
    fn inside_of_object_casts_rays() {
        // 0: no overlapping collidables; 1: outward hits (no inward); 2: outward
        // misses, inward hits (true); 3: every cast misses; 4: an untested layer;
        // 5: a layer above 0x1a; 6: a null collidable; 7: the first collidable's type
        // is skipped, the second's inward cast hits.
        for case in 0..8u32 {
            Diff::new(entry!(
                0x00c6_fa20,
                cc::bhk_character_controller_check_inside_of_object(Ctl) -> bool
            ))
            .hk()
            .setup(move |e, _| {
                for (address, value) in [
                    (FLOAT_ZERO, 0u32),
                    (INVERSE_SCALE, 2.0f32.to_bits()),
                    (QUARTER, 0.25f32.to_bits()),
                ] {
                    e.map(address, 4);
                    e.set_global(address, value);
                }
                e.map(THIRTY_TWO, 8);
                e.set_global(THIRTY_TWO, 32.0f64);
                e.map(ZERO_VECTOR, 0x10);
                for lane in 0..4u32 {
                    e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
                }
                e.register(SET_TRANSFORMED_INVERSE_POS, |e, a| {
                    for word in 0..4 {
                        let w = e.mem.u32(a[2] + 4 * word);
                        e.mem.set_u32(a[0] + 4 * word, w);
                    }
                    Ret::default()
                });
                let this = controller(e);
                e.mem.set_f32(this + 0x564, 8.0);
                e.mem.set_f32(this + 0x5f0, 1.5);
                let phantom = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x594, phantom);
                let hk = e.mem.alloc(0x400);
                e.mem.set_u32(phantom + 8, hk);
                for word in 0..16u32 {
                    e.mem.set_f32(hk + 0xb0 + 4 * word, 0.125 * word as f32);
                }
                let entries = e.mem.alloc(0x40);
                e.mem.set_u32(hk + 0x160, entries);
                put_vtable_at(e, 0x7009_1000, &[(0x20, RAY_CAST_SLOT)]);
                let counter = e.mem.alloc(4);
                e.mem.set_u32(counter, 0);
                let hits_after = match case {
                    1 | 5 => 0u32,
                    2 | 7 => 3,
                    _ => 100,
                };
                e.register_double(RAY_CAST_SLOT, move |e, a| {
                    let n = e.mem.u32(counter);
                    e.mem.set_u32(counter, n + 1);
                    if n >= hits_after {
                        e.mem.set_f32(a[2] + 0x10, 0.5);
                    }
                    Ret::default()
                });
                let mut collidable = |e: &mut Engine, layer: u32, kind: u32| {
                    let block = e.mem.alloc(0x40);
                    let c = block + 0x10;
                    let shape = e.mem.alloc(0x100);
                    e.mem.set_u32(shape, 0x7009_1000);
                    e.mem.set_u32(shape + 0xc, kind);
                    e.mem.set_u32(c, shape);
                    e.mem.set_u32(c + 0x1c, layer);
                    e.mem.set_u32(c + 8, hk);
                    c
                };
                let count = match case {
                    0 => 0,
                    6 => {
                        e.mem.set_u32(entries + 4, 0);
                        1
                    }
                    7 => {
                        let first = collidable(e, 9, 5);
                        let second = collidable(e, 9, 6);
                        e.mem.set_u32(entries + 4, first);
                        e.mem.set_u32(entries + 0xc, second);
                        2
                    }
                    1 | 2 | 3 => {
                        let kind = [6u32, 8, 10][(case - 1) as usize];
                        let contact = collidable(e, 9, kind);
                        e.mem.set_u32(entries + 4, contact);
                        1
                    }
                    4 => {
                        let contact = collidable(e, 4, 6);
                        e.mem.set_u32(entries + 4, contact);
                        1
                    }
                    _ => {
                        let contact = collidable(e, 0x24, 6);
                        e.mem.set_u32(entries + 4, contact);
                        1
                    }
                };
                e.mem.set_i32(hk + 0x164, count);
                vec![this]
            })
            .run()
            .assert_same();
        }
    }

    const SUPPORT_UNSET: u32 = 0x0102_efc4;
    const MAX_TILT_DEGREES: u32 = 0x011b_0148;
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const NEGATIVE_DEGREES_TO_RADIANS: u32 = 0x0106_4f68;
    const X87_SLOPE_HELPER: u32 = 0x00ec_9050;

    #[test]
    fn pitch_and_roll_update() {
        // 0: bit 18; 1: timer 0; 2: timer NaN; 3: from the normal (roll then pitch);
        // 4: support heights, a positive angle within the limit; 5: a negative angle
        // beyond it; 6: equal lanes; 7: an unset lane is probed.
        for case in 0..8u32 {
            Diff::new(entry!(0x00c7_0060, cc::fn_00c70060(Ctl)))
                .hk()
                .ignore_calls(&[0x004b_4ad0])
                .setup(move |e, _| {
                    for (address, value) in [
                        (FLOAT_ZERO, 0u32),
                        (MAX_TILT_DEGREES, 47.0f32.to_bits()),
                        (SUPPORT_UNSET, 0x0080_0000),
                    ] {
                        e.map(address, 4);
                        e.set_global(address, value);
                    }
                    for (address, value) in [
                        (DEGREES_TO_RADIANS, 0.017_453_292f64),
                        (NEGATIVE_DEGREES_TO_RADIANS, -0.017_453_292),
                        (MINUS_ONE, -1.0),
                    ] {
                        e.map(address, 8);
                        e.set_global(address, value);
                    }
                    e.register_double(X87_SLOPE_HELPER, move |_, _| Ret {
                        st0: match case {
                            4 => 0.5,
                            5 => -1.0,
                            6 => 0.0,
                            _ => 0.1,
                        },
                        ..Ret::default()
                    });
                    let this = controller(e);
                    e.mem.set_f32(this + 0x5f4, 2.0);
                    e.mem.set_f32(this + 0x550, 0.25);
                    e.mem.set_f32(this + 0x554, -0.25);
                    e.mem
                        .set_f32(this + 0x558, if case == 3 { 1.5 } else { 0.5 });
                    e.mem.set_f32(
                        this + 0x530,
                        match case {
                            1 => 0.0,
                            2 => f32::NAN,
                            _ => 2.0,
                        },
                    );
                    for (lane, value) in [0.5f32, -2.0, 0.0, 0.0].into_iter().enumerate() {
                        e.mem.set_f32(this + 0x450 + 4 * lane as u32, value);
                    }
                    for (lane, value) in [1.0f32, 3.0, 2.0, 4.0].into_iter().enumerate() {
                        e.mem.set_f32(this + 0x460 + 4 * lane as u32, value);
                    }
                    if case == 6 {
                        e.mem.set_f32(this + 0x464, 1.0);
                    }
                    if case == 7 {
                        e.mem.set_f32(this + 0x460, f32::from_bits(0x0080_0000));
                    }
                    e.mem.set_u32(
                        this + 0x414,
                        match case {
                            0 => 0x4_0000,
                            3 => 0x0200_0000 | 0x0400_0000,
                            4 => 1 | 0x0200_0000,
                            5 => 1 | 0x0400_0000,
                            6 | 7 => 1 | 0x0200_0000,
                            _ => 0,
                        },
                    );
                    let phantom = e.mem.alloc(0x120);
                    e.mem.set_u32(this + 0x594, phantom);
                    let hk = e.mem.alloc(0x100);
                    e.mem.set_u32(phantom + 8, hk);
                    for (offset, value) in [(0u32, 1.0f32), (0x14, 1.0), (0x28, 1.0)] {
                        e.mem.set_f32(hk + 0xb0 + offset, value);
                    }
                    if case == 7 {
                        e.map(PROBE_DEPTH, 8);
                        e.set_global(PROBE_DEPTH, 25.0f64);
                        e.map(ZERO_VECTOR, 0x10);
                        for lane in 0..4u32 {
                            e.mem.set_u32(ZERO_VECTOR + 4 * lane, 0);
                            e.mem.set_f32(this + 0x5b0 + 4 * lane, (lane + 1) as f32);
                        }
                        let proxy = e.mem.alloc(0x40);
                        e.mem.set_u32(this + 8, proxy);
                        let probe_phantom = e.mem.alloc(0x20);
                        e.mem.set_u32(proxy + 0x30, probe_phantom);
                        let world = e.mem.alloc(0x400);
                        e.mem.set_u32(probe_phantom + 8, world);
                        let caster = e.mem.alloc(0x40);
                        e.mem.set_u32(world + 0x350, caster);
                        let cast_table = e.mem.alloc(0x100);
                        e.mem.set_u32(cast_table + 0xc8, CAST_SLOT);
                        e.mem.set_u32(caster, cast_table);
                        e.register_double(CAST_SLOT, |e, a| {
                            e.mem.set_f32(a[1] + 0xd0, 0.5);
                            answer(1)
                        });
                        e.register(RAY_FILTER_INFO, |e, a| {
                            e.mem.set_u32(a[1], 0x1234);
                            Ret::default()
                        });
                    }
                    vec![this]
                })
                .run()
                .assert_same();
        }
    }
}
