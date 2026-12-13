//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkCharacterProxy`: the `ahkpCharacterProxy` constructor and deleting destructor, the
//! binary load/link/save/register, the detach and teardown, the clone and cinfo management,
//! `Init`, `Link` and the viewer strings, each native version against its translation on the
//! same memory and inputs.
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

mod character_proxy {
    use super::*;
    use engine_typed::havok::character_proxy as cp;

    const SCOPE_WORD: u32 = 0x2b4;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HKP_CHARACTER_PROXY_CONSTRUCT: u32 = 0x00ca_da70;
    const HKP_CHARACTER_PROXY_DESTRUCT: u32 = 0x00ca_db00;
    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
    const PHANTOM_REMOVE_LISTENER: u32 = 0x00d0_7c10;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
    const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
    const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
    const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
    const SERIALIZABLE_CLONE_LOCK: u32 = 0x00c8_76f0;
    const SERIALIZABLE_CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
    const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const POINT_COLLECTOR_CONSTRUCT: u32 = 0x00cd_3410;
    const STREAM_BEFORE_LOAD: u32 = 0x00a6_45b0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const COPY_POINT: u32 = 0x0045_8620;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const GET_POSITION: u32 = 0x00ca_c910;
    const GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
    const COPY_INFO_TO_PROXY: u32 = 0x00ca_c9a0;
    const PROXY_RTTI: u32 = 0x0126_8344;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const POSITION_NAME: u32 = 0x010c_8400;
    const VELOCITY_NAME: u32 = 0x010c_83fc;
    const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
    const COUNT_CHARACTER_PROXY: u32 = 0x0126_8340;
    const ZERO: u32 = 0x0101_1d78;
    const ONE: u32 = 0x0101_2068;

    fn object_with_slots(e: &mut Engine, vtable: u32, size: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x100];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    /// Maps the thread's memory router: the index at `01268108`, the platform TLS getter
    /// answering `router` for it.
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

    /// A memory router whose allocator slots `4` (allocate), `8` (free) and `0x10` (free with
    /// bytes) are the doubles `0x0900_0010`, `0x0900_0011` and `0x0900_0013`.
    fn install_heap(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x0200_1000,
            0x20,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        route_memory(e, router);
        e.register_double(0x0900_0010, |e, a| answer(e.mem.alloc(a[1])));
        e.register(0x0900_0011, nothing);
        e.register_double(0x0900_0012, |e, a| {
            let requested = e.mem.u32(a[1]);
            answer(e.mem.alloc(requested))
        });
        e.register(0x0900_0013, nothing);
    }

    /// The proxy at `this`, its Havok object at `+8`, the shape phantom of that object at
    /// `+0x30` and the phantom's owner at `+0xC`. Returns `(this, hk, phantom, owner)`.
    fn proxy_with_phantom(e: &mut Engine) -> (u32, u32, u32, u32) {
        let this = e.mem.alloc(0x3e0);
        let hk = e.mem.alloc(0xd0);
        let phantom = e.mem.alloc(0x20);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, hk);
        e.mem.set_u32(hk + 0x30, phantom);
        e.mem.set_u32(phantom + 0xc, owner);
        (this, hk, phantom, owner)
    }

    #[test]
    fn construct_installs_the_vtables_and_the_up_vector() {
        Diff::new(entry!(
            0x00ca_bec0,
            cp::ahkp_character_proxy_construct(
                Ptr<cp::AhkpCharacterProxy>,
                Ptr,
            ) -> Ptr<cp::AhkpCharacterProxy>
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(HKP_CHARACTER_PROXY_CONSTRUCT, nothing);
            for (address, value) in [(ZERO, 0.25f32), (ONE, 3.0)] {
                e.map(address, 4);
                e.set_global(address, value);
            }
            let this = e.mem.alloc(0xd0);
            e.mem.set_u32(this + 0xc0, 0x1234);
            vec![this, 0x7000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_clears_the_shape_phantom_of_the_cinfo() {
        Diff::new(entry!(
            0x00ca_bff0,
            cp::bhk_character_proxy_load_binary(Ptr<cp::BhkCharacterProxy>, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(STREAM_BEFORE_LOAD, nothing);
            e.register(SERIALIZABLE_LOAD_BINARY, nothing);
            let info = e.mem.alloc(0x80);
            e.mem.set_u32(info + 0x48, 0x77);
            let proxy = object_with_slots(e, 0x0200_0000, 0x3e0, &[(0xb4, 0x0900_0001)]);
            e.register_double(0x0900_0001, move |_, _| answer(info));
            vec![proxy, 0x5000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_object_stores_the_linked_havok_object() {
        Diff::new(entry!(
            0x00ca_c030,
            cp::bhk_character_proxy_link_object(Ptr<cp::BhkCharacterProxy>, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            e.register(SERIALIZABLE_LINK_OBJECT, nothing);
            let info = e.mem.alloc(0x80);
            let proxy = object_with_slots(e, 0x0200_0000, 0x3e0, &[(0xb4, 0x0900_0001)]);
            e.register_double(0x0900_0001, move |_, _| answer(info));
            let linked = e.mem.alloc(0x10);
            e.mem.set_u32(linked + 8, 0xabc0);
            let present = c.word(0) != 0;
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
                answer(if present { linked } else { 0 })
            });
            vec![proxy, 0x5000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_streamables_registers_the_phantom_owner() {
        Diff::new(entry!(
            0x00ca_c070,
            cp::bhk_character_proxy_register_streamables(Ptr<cp::BhkCharacterProxy>, u32) -> u32
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            let (this, _, _, owner) = proxy_with_phantom(e);
            if c.word(0) != 0 {
                object_with_slots(e, 0x0200_2000, 0x20, &[(0x54, 0x0900_0020)]);
                e.mem.set_u32(owner, 0x0200_2000);
            } else {
                e.mem.set_u32(this + 8, 0);
            }
            e.register(0x0900_0020, nothing);
            e.register(NI_OBJECT_REGISTER_STREAMABLES, |_, _| answer(7));
            vec![this, 0x5000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_binary_writes_the_phantom_owner_or_zero() {
        Diff::new(entry!(
            0x00ca_c0b0,
            cp::bhk_character_proxy_save_binary(Ptr<cp::BhkCharacterProxy>, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            let (this, _, _, _) = proxy_with_phantom(e);
            if c.word(0) == 0 {
                e.mem.set_u32(this + 8, 0);
            }
            let stream = object_with_slots(e, 0x0200_3000, 0x20, &[(0x30, 0x0900_0030)]);
            e.register(0x0900_0030, nothing);
            e.register(SERIALIZABLE_SAVE_BINARY, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn deleting_destructor_frees_with_the_stored_size_only_on_request() {
        Diff::new(entry!(
            0x00ca_c120,
            cp::ahkp_character_proxy_scalar_deleting_destructor(
                Ptr<cp::AhkpCharacterProxy>,
                u8,
            )
                -> Ptr<cp::AhkpCharacterProxy>
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            install_heap(e);
            e.register(HKP_CHARACTER_PROXY_DESTRUCT, nothing);
            let this = e.mem.alloc(0xd0);
            e.mem.set_u16(this + 4, 0xd0);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn detaching_removes_the_listeners_and_empties_both_arrays() {
        Diff::new(entry!(
            0x00ca_c150,
            cp::fn_00cac150(Ptr<cp::AhkpCharacterProxy>)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(ENTITY_REMOVE_LISTENER, nothing);
            e.register(PHANTOM_REMOVE_LISTENER, nothing);
            let this = e.mem.alloc(0xd0);
            let bodies = e.mem.alloc(8);
            e.mem.set_u32(bodies, 0x1000);
            e.mem.set_u32(bodies + 4, 0x2000);
            let phantoms = e.mem.alloc(4);
            e.mem.set_u32(phantoms, 0x3000);
            e.mem.set_u32(this + 0x8c, bodies);
            e.mem.set_u32(this + 0x90, 2);
            e.mem.set_u32(this + 0x98, phantoms);
            e.mem.set_u32(this + 0x9c, 1);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clone_copies_members_into_a_new_object_under_the_clone_lock() {
        Diff::new(entry!(
            0x00ca_c250,
            cp::bhk_character_proxy_create_clone(Ptr<cp::BhkCharacterProxy>, u32) -> u32
        ))
        .inputs(&[Input::Of(&[0u32, 1])])
        .goes_by_address(&[0x00c6_ce80])
        .setup(|e, c| {
            e.register(SERIALIZABLE_CLONE_LOCK, nothing);
            e.register(SERIALIZABLE_CLONE_UNLOCK, nothing);
            e.map(COUNT_CHARACTER_PROXY, 4);
            e.mem.set_u32(COUNT_CHARACTER_PROXY, 4);
            let block = e.mem.alloc(0x3e0);
            let fails = c.word(0) == 0;
            e.register_double(HEAP_ALLOCATE, move |_, _| {
                answer(if fails { 0 } else { block })
            });
            e.register_double(0x00c6_ce80, |_, _| answer(0));
            e.register(SERIALIZABLE_COPY_MEMBERS, nothing);
            vec![e.mem.alloc(0x3e0), 0x2222]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_builds_the_havok_proxy_between_the_message_toggles() {
        Diff::new(entry!(
            0x00ca_c300,
            cp::bhk_character_proxy_init(Ptr<cp::BhkCharacterProxy>, Ptr)
        ))
        .inputs(&[Input::Word, Input::Word])
        .goes_by_address(&[0x00ca_bec0, 0x00c8_5750])
        .setup(|e, _| {
            let allocator = object_with_slots(e, 0x0200_1000, 0x20, &[(4, 0x0900_0010)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
            e.register_double(0x0900_0010, |e, a| answer(e.mem.alloc(a[1])));
            let reporter = object_with_slots(e, 0x0200_4000, 0x20, &[(0x10, 0x0900_0040)]);
            e.map(HAVOK_ERROR_OBJECT, 4);
            e.mem.set_u32(HAVOK_ERROR_OBJECT, reporter);
            e.register(0x0900_0040, nothing);
            e.register(HKP_CHARACTER_PROXY_CONSTRUCT, nothing);
            e.register(0x00ca_bec0, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            let proxy = object_with_slots(
                e,
                0x0200_0000,
                0x3e0,
                &[(0x8c, 0x0900_0041), (0xbc, 0x0900_0042)],
            );
            e.register(0x0900_0041, nothing);
            e.register(0x0900_0042, nothing);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x66);
            vec![proxy, 0x9000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releasing_the_owner_deletes_it_when_the_count_reaches_zero() {
        Diff::new(entry!(
            0x00ca_c410,
            cp::fn_00cac410(Ptr<cp::BhkCharacterProxy>)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            let (this, _, _, owner) = proxy_with_phantom(e);
            object_with_slots(e, 0x0200_2000, 0x20, &[(0, 0x0900_0050), (4, 0x0900_0051)]);
            e.mem.set_u32(owner, 0x0200_2000);
            e.register(0x0900_0050, nothing);
            e.register(0x0900_0051, nothing);
            let remaining = c.word(0);
            e.register_double(INTERLOCKED_DECREMENT, move |_, _| answer(remaining));
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_takes_or_drops_a_reference_and_points_the_havok_proxy_at_us() {
        Diff::new(entry!(
            0x00ca_c4b0,
            cp::bhk_character_proxy_link(Ptr<cp::BhkCharacterProxy>, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, _| {
            let (this, hk, _, _) = proxy_with_phantom(e);
            e.register(REF_OBJECT_LINK, nothing);
            e.register(INTERLOCKED_INCREMENT, |_, _| answer(1));
            e.register(INTERLOCKED_DECREMENT, |_, _| answer(5));
            e.mem.set_u32(hk + 0xc0, 0xdead);
            vec![this, 1]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_cinfo_allocates_once_and_hands_it_to_the_havok_proxy() {
        Diff::new(entry!(
            0x00ca_c520,
            cp::bhk_character_proxy_create_cinfo(Ptr<cp::BhkCharacterProxy>, Ptr) -> u32
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            install_heap(e);
            // The defaults `fn_00c6cde0` reads.
            for address in [
                0x0101_1d78u32,
                0x0101_2068,
                0x0101_e2bc,
                0x0101_81bc,
                0x0101_7b78,
                0x0104_da48,
                0x0101_ff38,
            ] {
                e.map(address, 4);
                e.mem.set_u32(address, 0);
            }
            let this = e.mem.alloc(0x3e0);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 0xc, 0x4000);
            }
            let hk = e.mem.alloc(0xd0);
            e.mem.set_u32(this + 8, hk);
            e.register(COPY_INFO_TO_PROXY, nothing);
            let created = e.mem.alloc(4);
            e.mem.set_u32(created, 0xffff_ffff);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn kill_cinfo_frees_the_cinfo_only_when_asked() {
        Diff::new(entry!(
            0x00ca_c5e0,
            cp::bhk_character_proxy_kill_cinfo(Ptr<cp::BhkCharacterProxy>, u32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .setup(|e, c| {
            install_heap(e);
            let this = e.mem.alloc(0x3e0);
            if c.word(0) != 2 {
                e.mem.set_u32(this + 0xc, 0x4000);
            }
            vec![this, u32::from(c.word(0) != 0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn teardown_brackets_the_detach_with_slot_0x98_and_ends_in_the_collector() {
        Diff::new(entry!(
            0x00ca_c680,
            cp::fn_00cac680(Ptr<cp::BhkCharacterProxy>) -> u32
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let this = object_with_slots(e, 0x0200_0000, 0x3e0, &[(0x98, 0x0900_0060)]);
            let hk = e.mem.alloc(0xd0);
            e.mem.set_u32(this + 8, hk);
            object_with_slots(e, 0x0200_5000, 0x20, &[(8, 0x0900_0061)]);
            e.mem.set_u32(this + 0x10, 0x0200_5000);
            e.register(0x0900_0060, nothing);
            e.register_double(0x0900_0061, |_, a| answer(a[0] + 2));
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn viewer_strings_append_the_class_position_and_velocity() {
        Diff::new(entry!(
            0x00ca_c6b0,
            cp::bhk_character_proxy_get_viewer_strings(Ptr<cp::BhkCharacterProxy>, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            let proxy = object_with_slots(e, 0x0200_0000, 0x3e0, &[(0x94, 0x0900_0070)]);
            let hk = e.mem.alloc(0xd0);
            if c.word(0) != 0 {
                e.mem.set_u32(proxy + 8, hk);
            }
            e.register(0x0900_0070, nothing);
            e.map(PROXY_RTTI, 4);
            e.set_global(PROXY_RTTI, 0x1111u32);
            e.map(DEFAULT_VECTOR, 0x10);
            let strings = e.mem.alloc(0x20);
            e.mem.set_u16(strings + 8, 8);
            e.mem.set_u16(strings + 0xe, 4);
            e.register(SERIALIZABLE_GET_VIEWER_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, a| answer(a[0] + 0x10));
            e.register(GET_POSITION, |_, _| answer(0x0100_1000));
            e.register(GET_LINEAR_VELOCITY, |_, _| answer(0x0100_2000));
            e.register(COPY_POINT, nothing);
            e.register(NI_POINT3_GET_VIEWER_STRING, |_, a| answer(a[1]));
            e.register_double(STRINGS_SET_AT, |e, a| {
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            e.register(STRINGS_GROW, nothing);
            vec![proxy, strings]
        })
        .run()
        .assert_same();
    }
}
