//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkConstraintManager`: the constraint type's name and Cinfo constructor, and the manager's
//! `GetInfo`, clone and binary load, each native version against its translation on the same
//! memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words. Callees outside the family are doubled; a callee that is a
//! family member runs for real, as it does in play, so its own callees are doubled too.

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

mod constraint_manager {
    use super::*;
    use engine_typed::havok::constraint_manager as cm;

    const SCOPE_WORD: u32 = 0x2b4;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const TYPE_0_CONSTRUCT: u32 = 0x00cb_9c30;
    const DATA_TYPE_SLOT: u32 = 0x0900_0020;
    const DESTRUCT_SLOT: u32 = 0x0900_0000;
    const CLONE_SLOT: u32 = 0x0900_0004;
    const LOAD_SLOT: u32 = 0x0900_0008;
    const INFO_VTABLE: u32 = 0x00ff_1000;

    /// The Cinfo vtable: destructor (`+0`), clone (`+4`) and load (`+8`). The clone and load
    /// slots store a fresh data object at `+4` of the Cinfo; the destructor does nothing.
    fn install_info_vtable(e: &mut Engine) {
        e.put_vtable(INFO_VTABLE, &[DESTRUCT_SLOT, CLONE_SLOT, LOAD_SLOT]);
        e.register(DESTRUCT_SLOT, nothing);
        e.register(CLONE_SLOT, |e, a| {
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(a[0] + 4, data);
            Ret::default()
        });
        e.register(LOAD_SLOT, |e, a| {
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(a[0] + 4, data);
            Ret::default()
        });
        e.register(ADD_REFERENCE, nothing);
        e.register(REMOVE_REFERENCE, nothing);
    }

    #[test]
    fn get_type_name_names_the_constraint_types() {
        Diff::new(entry!(
            0x00cf_4790,
            cm::bhk_constraint_manager_get_type_name(u32) -> u32
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[
            0u32,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            0xffff_ffff,
        ])])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
    }

    #[test]
    fn fn_00cf4820_initialises_the_type_3_cinfo() {
        Diff::new(entry!(0x00cf_4820, cm::fn_00cf4820(Ptr) -> Ptr))
            .family(&engine_typed::havok::HAVOK)
            .inputs(&[Input::Word])
            .setup(|e, _| {
                let object = e.mem.alloc(0x14);
                for offset in [0u32, 4, 8, 0xc, 0x10] {
                    e.mem.set_u32(object + offset, 0xdead_beef);
                }
                vec![object]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn get_info_constructs_the_cinfo_of_the_type() {
        Diff::new(entry!(
            0x00cf_4840,
            cm::bhk_constraint_manager_get_info(u32) -> Ptr
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 3, 4, 5, 11, 14, 0xffff_ffff])])
        .setup(|e, c| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            let constraint_type = c.word(0);
            for constructor in [
                0x00cb_9c30u32,
                0x009b_a550,
                0x00c8_8430,
                0x00cc_7590,
                0x00cb_9c50,
                0x00c7_fb20,
                0x00cc_51c0,
                0x00cc_7f10,
                0x00ca_9a80,
            ] {
                e.register(constructor, |_, a| a[0].into_ret());
            }
            vec![constraint_type]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clone_clones_the_data_through_the_cinfo() {
        Diff::new(entry!(
            0x00cf_4a30,
            cm::bhk_constraint_manager_clone(Ptr, Ptr) -> Ptr
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 4])])
        .setup(|e, c| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            install_info_vtable(e);
            e.register(MEMORY_ALLOCATE, |e, a| {
                let block = e.mem.alloc(a[1]);
                e.mem.set_u32(block, INFO_VTABLE);
                block.into_ret()
            });
            e.register(TYPE_0_CONSTRUCT, |_, a| a[0].into_ret());
            let data = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0x20, DATA_TYPE_SLOT);
            e.mem.set_u32(data, vtable);
            let type_word = if c.word(0) == 0 { 0u32 } else { 4 };
            e.register_double(DATA_TYPE_SLOT, move |_, _| answer(type_word));
            vec![data, 0x9000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_loads_the_data_of_the_read_type() {
        const READER: u32 = 0x0900_0100;
        Diff::new(entry!(
            0x00cf_4af0,
            cm::bhk_constraint_manager_load_binary(Ptr) -> Ptr
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 5])])
        .setup(|e, c| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            install_info_vtable(e);
            e.register(MEMORY_ALLOCATE, |e, a| {
                let block = e.mem.alloc(a[1]);
                e.mem.set_u32(block, INFO_VTABLE);
                block.into_ret()
            });
            e.register(TYPE_0_CONSTRUCT, |_, a| a[0].into_ret());
            let stream = e.mem.alloc(0x300);
            let input = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x24c, input);
            e.mem.set_u32(input + 8, READER);
            let type_word = c.word(0);
            e.register_double(READER, move |e, a| {
                e.mem.set_u32(a[1], type_word);
                let size_cell = e.mem.u32(a[3]);
                e.mem.set_u32(a[0] + 0x14, size_cell);
                a[2].into_ret()
            });
            vec![stream]
        })
        .run()
        .assert_same();
    }
}
