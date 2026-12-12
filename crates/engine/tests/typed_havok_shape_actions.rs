//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
use engine_core::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
    let log = Rc::clone(log);
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret(eax)
    });
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x400);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}
fn stream_fixture(e: &mut Engine, log: &Calls) -> u32 {
    let io = e.mem.alloc(0x20);
    e.mem.set_u32(io + 8, 0x0900_0008);
    e.mem.set_u32(io + 0xc, 0x0900_000c);
    let reader = Rc::clone(log);
    e.register_double(0x0900_0008, move |e, a| {
        reader.borrow_mut().push((0x0900_0008, a.to_vec()));
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, 0x10 + i as u8);
        }
        ret(a[2])
    });
    let writer = Rc::clone(log);
    e.register_double(0x0900_000c, move |_, a| {
        writer.borrow_mut().push((0x0900_000c, a.to_vec()));
        ret(a[2])
    });
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u8(stream + 0x1e4, 1);
    e.mem.set_u8(stream + 0x1e5, 1);
    stream
}
mod bhkmousespringaction {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const COUNT_MOUSE_SPRING_ACTION: u32 = 0x0126_8124;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const UNARY_DESTRUCT: u32 = 0x00c8_6720;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;

    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const UNARY_COPY_MEMBERS: u32 = 0x00c8_6800;
    const POOL_FREE: u32 = 0x00aa_4060;
    #[test]
    fn bhk_mouse_spring_action_destruct() {
        Diff::new(entry!(
            0x00c8_6cb0,
            shape_actions::bhkmousespringaction::bhk_mouse_spring_action_destruct(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(COUNT_MOUSE_SPRING_ACTION, 2u32);
            let log: Calls = Rc::default();
            record(e, SERIALIZABLE_KILL, 0, &log);
            record(e, UNARY_DESTRUCT, 0, &log);
            let this = e.mem.alloc(0x10);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00c8_6de0, shape_actions::bhkmousespringaction::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object + 0xc, 7);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mouse_spring_action_load_binary() {
        Diff::new(entry!(
            0x00c8_6e80,
            shape_actions::bhkmousespringaction::bhk_mouse_spring_action_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..12 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x40, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mouse_spring_action_create_clone() {
        Diff::new(entry!(0x00c8_7010, shape_actions::bhkmousespringaction::bhk_mouse_spring_action_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let clone = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, UNARY_COPY_MEMBERS, 0, &log);
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x77);
                args![0x5000u32, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn gives_the_pool_block_back_only_when_asked() {
        Diff::new(entry!(
            0x00c8_71c0,
            shape_actions::bhkmousespringaction::gives_the_pool_block_back_only_when_asked(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, POOL_FREE, 0, &log);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x77);
            let this = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x20);
            let info = base + 8;
            e.mem.set_u8(info - 1, 8);
            e.mem.set_u32(this + 0xc, info);
            args![this, 0x0100u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhklistshape {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const COLLECTION_DESTRUCT: u32 = 0x00cd_2de0;
    const COUNT_LIST_SHAPE: u32 = 0x0126_81a0;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;

    const READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const STREAM_LOAD_ARRAY: u32 = 0x00cf_10f0;
    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
    const REGISTER_STREAMABLES_BASE: u32 = 0x00aa_0ad0;
    fn list(e: &mut Engine, wrappers: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let shape = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        let count_function = shape | 0x4000_0000;
        e.mem.set_u32(table + 4, count_function);
        e.mem.set_u32(table + 8, SUB_FIRST_KEY);
        e.mem.set_u32(table + 0xc, SUB_NEXT_KEY);
        e.mem.set_u32(table + 0x10, SUB_WORD);
        e.mem.set_u32(shape + 0x10, table);
        let children = e.mem.alloc(0x10 * wrappers.len() as u32 + 0x10);
        for (i, wrapper) in wrappers.iter().enumerate() {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child + 8, *wrapper);
            e.mem.set_u32(children + 0x10 * i as u32, child);
        }
        e.mem.set_u32(shape + 0x18, children);
        e.mem.set_u32(this + 8, shape);
        let count = wrappers.len() as u32;
        e.register_double(count_function, move |_, _| ret(count));
        (this, shape)
    }
    fn recording_wrapper(e: &mut Engine, slots: &[(u32, u32)], log: &Calls) -> u32 {
        for (_, target) in slots {
            record(e, *target, 1, log);
        }
        vobject(e, 0x20, slots)
    }
    const SUB_FIRST_KEY: u32 = 0x0900_0108;
    const SUB_NEXT_KEY: u32 = 0x0900_010c;
    const SUB_WORD: u32 = 0x0900_0110;
    const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
    #[test]
    fn bhk_list_shape_destruct() {
        Diff::new(entry!(
            0x00c8_adf0,
            shape_actions::bhklistshape::bhk_list_shape_destruct(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(COUNT_LIST_SHAPE, 3u32);
            let log: Calls = Rc::default();
            record(e, SERIALIZABLE_KILL, 0, &log);
            record(e, COLLECTION_DESTRUCT, 0, &log);
            let this = e.mem.alloc(0x14);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00c8_ae60, shape_actions::bhklistshape::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let object = e.mem.alloc(0x14);
                e.mem.set_u32(object + 0xc, 5);
                e.mem.set_u32(object + 0x10, 6);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_list_shape_copy_members() {
        Diff::new(entry!(
            0x00c8_b000,
            shape_actions::bhklistshape::bhk_list_shape_copy_members(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, SHAPE_COPY_MEMBERS, 0, &log);

            let shared = vobject(e, 0x20, &[(0xd0, 0x0900_0310)]);
            record(e, 0x0900_0310, 1, &log);
            let clone_hk = e.mem.alloc(0x10);
            let clone = e.mem.alloc(0x10);
            e.mem.set_u32(clone + 8, clone_hk);
            let second = vobject(e, 0x20, &[(0xd0, 0x0900_0314), (0x48, 0x0900_0318)]);
            record(e, 0x0900_0314, 0, &log);
            record(e, 0x0900_0318, clone, &log);
            let third = vobject(e, 0x20, &[(0xd0, 0x0900_0314), (0x48, 0x0900_031c)]);
            record(e, 0x0900_031c, 0, &log);
            let mut entries = Vec::new();
            for wrapper in [shared, second, third, 0] {
                let entry = e.mem.alloc(0x10);
                e.mem.set_u32(entry + 8, wrapper);
                entries.push(entry);
            }
            entries.push(0);
            let data = e.mem.alloc(0x20);
            for (i, entry) in entries.iter().enumerate() {
                e.mem.set_u32(data + 4 * i as u32, *entry);
            }
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 4, data);
            e.mem.set_u32(info + 8, 5);
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0320)]);
            e.register_double(0x0900_0320, move |_, _| ret(info));
            args![this, 0x1000u32, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_load_binary() {
        Diff::new(entry!(
            0x00c8_b1d0,
            shape_actions::bhklistshape::bhk_list_shape_load_binary(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, READ_MULTIPLE_LINK_IDS, 0, &log);
            record(e, SHAPE_LOAD_BINARY, 0, &log);
            record(e, SWAP_HK_ARRAY, 0, &log);
            record(e, STREAM_LOAD_ARRAY, 0, &log);
            record(e, 0x0900_0340, 0x60, &log);
            let info = e.mem.alloc(0x20);
            e.register_double(0x0900_0344, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xa8, 0x0900_0340), (0xb4, 0x0900_0344)]);
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_register_streamables() {
        Diff::new(entry!(0x00c8_b240, shape_actions::bhklistshape::bhk_list_shape_register_streamables(Ptr, u32) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, REGISTER_STREAMABLES_BASE, 0, &log);
                let first = recording_wrapper(e, &[(0x54, 0x0900_0350)], &log);
                let second = recording_wrapper(e, &[(0x54, 0x0900_0350)], &log);
                let (this, _shape) = list(e, &[first, 0, second]);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_list_shape_can_share() {
        Diff::new(entry!(0x00c8_b440, shape_actions::bhklistshape::bhk_list_shape_can_share(Ptr, u32) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, SHAPE_CAN_SHARE, 1, &log);
                let yes = recording_wrapper(e, &[(0xd0, 0x0900_0360)], &log);
                let no = vobject(e, 0x20, &[(0xd0, 0x0900_0364)]);
                record(e, 0x0900_0364, 0, &log);
                let (this, _) = list(e, &[yes, no, yes]);
                args![this, 0x42u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_list_shape_build_display_geometry() {
        Diff::new(entry!(
            0x00c8_b4d0,
            shape_actions::bhklistshape::bhk_list_shape_build_display_geometry(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let first = recording_wrapper(e, &[(0xd4, 0x0900_0370)], &log);
            let second = recording_wrapper(e, &[(0xd4, 0x0900_0370)], &log);
            let (this, _) = list(e, &[first, second, 0]);
            args![this, 0x11u32, 0x22u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_list_shape_q_sub_material() {
        Diff::new(entry!(0x00c8_b540, shape_actions::bhklistshape::bhk_list_shape_q_sub_material(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                let none = vobject(e, 0x20, &[(0xcc, 0x0900_0380)]);
                record(e, 0x0900_0380, 0, &log);
                let source = vobject(e, 0x20, &[(0xe0, 0x0900_0384)]);
                record(e, 0x0900_0384, 7, &log);
                let some = vobject(e, 0x20, &[(0xcc, 0x0900_0388)]);
                record(e, 0x0900_0388, source, &log);
                let (this, _) = list(e, &[none, some, none]);
                e.mem.set_u32(this + 0x10, 0x3f);
                args![this, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkmalleableconstraint {
    use super::{record, ret, stream_fixture, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const BALL_AND_SOCKET_APPLY_SCALE: u32 = 0x00cc_96b0;
    const HINGE_APPLY_SCALE: u32 = 0x00cb_d9e0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
    const DATA_SIZE: u32 = 0xe0;
    const DEFAULT_STRENGTH: u32 = 0x0101_3ea4;
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const DATA_SET_CHILD: u32 = 0x00ca_9b40;
    const MANAGER_LOAD_BINARY: u32 = 0x00cf_4af0;
    fn cinfo_with_data(e: &mut Engine, wrapped: u32, strength: u32) -> (u32, u32) {
        let data = e.mem.alloc(DATA_SIZE);
        e.mem.set_u32(data + 0xc, wrapped);
        e.mem.set_u32(data + 0x1c, strength);
        let cinfo = e.mem.alloc(0x14);
        e.mem.set_u32(cinfo + 4, data);
        (cinfo, data)
    }
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    const MANAGER_SAVE_BINARY: u32 = 0x00cf_4bc0;
    #[test]
    fn hk_malleable_constraint_cinfo_apply_scale() {
        Diff::new(entry!(
            0x00ca_9940,
            shape_actions::bhkmalleableconstraint::hk_malleable_constraint_cinfo_apply_scale(
                f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, BALL_AND_SOCKET_APPLY_SCALE, 0, &log);
            record(e, HINGE_APPLY_SCALE, 0, &log);
            let kind = Rc::new(std::cell::Cell::new(0u32));
            let answer = Rc::clone(&kind);
            e.register_double(0x0900_0020, move |_, _| ret(answer.get()));
            let wrapped = vobject(e, 0x20, &[(0x20, 0x0900_0020)]);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 0xc, wrapped);
            let _scale = 2.0f32.to_bits();
            args![2.0f32, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00ca_99f0, shape_actions::bhkmalleableconstraint::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let object = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                e.mem.set_u32(object + 0xc, 9);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn ahkp_malleable_constraint_data_construct() {
        Diff::new(entry!(0x00ca_9aa0, shape_actions::bhkmalleableconstraint::ahkp_malleable_constraint_data_construct(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_3000, 0x1000);
                e.set_global(DEFAULT_STRENGTH, 0x7f80_0001u32);
                let log: Calls = Rc::default();
                record(e, BRIDGE_ATOM_INIT, 0, &log);
                let data = e.mem.alloc(DATA_SIZE);
                for word in 0..8 {
                    e.mem.set_u32(data + 4 * word, 0xffff_ffff);
                }
                args![data].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_malleable_constraint_cinfo_load_binary() {
        Diff::new(entry!(
            0x00ca_9ce0,
            shape_actions::bhkmalleableconstraint::hk_malleable_constraint_cinfo_load_binary(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let stream = stream_fixture(e, &log);
            let _io = e.mem.u32(stream + 0x24c);
            record(e, CINFO_LOAD_BINARY, 0, &log);
            record(e, MANAGER_LOAD_BINARY, 0x7000, &log);
            record(e, DATA_SET_CHILD, 0, &log);
            record(e, BRIDGE_ATOM_INIT, 0, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            let (cinfo, _data) = cinfo_with_data(e, 0, 0);
            args![cinfo, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_malleable_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00ca_9d50,
            shape_actions::bhkmalleableconstraint::hk_malleable_constraint_cinfo_save_binary(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let stream = stream_fixture(e, &log);
            let _io = e.mem.u32(stream + 0x250);
            record(e, CINFO_SAVE_BINARY, 0, &log);
            record(e, MANAGER_SAVE_BINARY, 0, &log);
            let (cinfo, _data) = cinfo_with_data(e, 0x4000, 0x3f80_0000);
            args![cinfo, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_malleable_constraint_cinfo_set_wrapped_constraint_data() {
        Diff::new(entry!(0x00ca_9e50, shape_actions::bhkmalleableconstraint::hk_malleable_constraint_cinfo_set_wrapped_constraint_data(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, DATA_SET_CHILD, 0, &log);
                let cinfo = e.mem.alloc(0x14);
                args![cinfo, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkmultisphereshape {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const COUNT_MULTI_SPHERE_SHAPE: u32 = 0x0126_83dc;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;

    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const STREAM_LOAD_ARRAY: u32 = 0x00cf_0f40;
    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
    #[test]
    fn bhk_multi_sphere_shape_destruct() {
        Diff::new(entry!(
            0x00cb_78b0,
            shape_actions::bhkmultisphereshape::bhk_multi_sphere_shape_destruct(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(COUNT_MULTI_SPHERE_SHAPE, 2u32);
            let log: Calls = Rc::default();
            record(e, SERIALIZABLE_KILL, 0, &log);
            record(e, SPHERE_REP_DESTRUCT, 0, &log);
            let this = e.mem.alloc(0x14);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00cb_7920, shape_actions::bhkmultisphereshape::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let object = e.mem.alloc(0x14);
                e.mem.set_u32(object + 0xc, 7);
                e.mem.set_u32(object + 0x10, 8);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_multi_sphere_shape_create_clone() {
        Diff::new(entry!(0x00cb_79d0, shape_actions::bhkmultisphereshape::bhk_multi_sphere_shape_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let clone = e.mem.alloc(0x14);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, 0x0900_0090, 0, &log);
                let this = vobject(e, 0x14, &[(0xc4, 0x0900_0090)]);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_multi_sphere_shape_load_binary() {
        Diff::new(entry!(
            0x00cb_7b20,
            shape_actions::bhkmultisphereshape::bhk_multi_sphere_shape_load_binary(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, SHAPE_LOAD_BINARY, 0, &log);
            record(e, SWAP_HK_ARRAY, 0, &log);
            record(e, STREAM_LOAD_ARRAY, 0, &log);
            record(e, 0x0900_004c, 0x44, &log);
            let info = e.mem.alloc(0x20);
            e.register_double(0x0900_0048, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xa8, 0x0900_004c), (0xb4, 0x0900_0048)]);
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkliquidaction {
    use super::{record, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const POOL_FREE: u32 = 0x00aa_4060;

    #[test]
    fn ni_t_map_delete_item() {
        Diff::new(entry!(
            0x00cb_d500,
            shape_actions::bhkliquidaction::ni_t_map_delete_item(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, POOL_FREE, 0, &log);
            let item = e.mem.alloc(0x10);
            e.mem.set_u32(item + 8, 0x1234);
            args![0u32, item].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkspringaction {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;

    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;

    const BINARY_COPY_MEMBERS: u32 = 0x00c8_a850;
    const BINARY_LOAD_BINARY: u32 = 0x00c8_a7a0;
    const BINARY_SAVE_BINARY: u32 = 0x00c8_aac0;
    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00cc_2bc0, shape_actions::bhkspringaction::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object + 0xc, 7);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_spring_action_create_clone() {
        Diff::new(entry!(0x00cc_2c60, shape_actions::bhkspringaction::bhk_spring_action_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let clone = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, 0x0900_00d0, 0, &log);
                let this = vobject(e, 0x10, &[(0xd0, 0x0900_00d0)]);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_spring_action_copy_members() {
        Diff::new(entry!(
            0x00cc_2d20,
            shape_actions::bhkspringaction::bhk_spring_action_copy_members(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, BINARY_COPY_MEMBERS, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_00b4, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_00b4)]);
            let process_info = e.mem.alloc(0x20);
            for lane in 0..8 {
                e.mem.set_f32(info + 0x10 + 4 * lane, 1.0 + lane as f32);
            }
            e.mem.set_f32(info + 0x30, 5.0);

            e.mem.set_f32(process_info + 0x10, 1.0);
            args![this, 0x77u32, process_info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_spring_action_load_binary() {
        Diff::new(entry!(
            0x00cc_2dc0,
            shape_actions::bhkspringaction::bhk_spring_action_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, BINARY_LOAD_BINARY, 0, &log);
            record(e, BINARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..11 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x3c, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmotoraction {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;

    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;

    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const UNARY_COPY_MEMBERS: u32 = 0x00c8_6800;
    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00cc_33a0, shape_actions::bhkmotoraction::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object + 0xc, 7);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_motor_action_load_binary() {
        Diff::new(entry!(
            0x00cc_3440,
            shape_actions::bhkmotoraction::bhk_motor_action_load_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x40);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
                e.mem.set_u32(info + offset, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_motor_action_create_clone() {
        Diff::new(entry!(0x00cc_3540, shape_actions::bhkmotoraction::bhk_motor_action_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let clone = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, UNARY_COPY_MEMBERS, 0, &log);
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x77);
                args![0x5000u32, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkstiffspringconstraint {
    use super::{record, stream_fixture, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
    const COUNT_STIFF_SPRING: u32 = 0x0126_85f4;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
    const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

    #[test]
    fn bhk_stiff_spring_constraint_destruct() {
        Diff::new(entry!(
            0x00cc_58c0,
            shape_actions::bhkstiffspringconstraint::bhk_stiff_spring_constraint_destruct(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(COUNT_STIFF_SPRING, 5u32);
            let log: Calls = Rc::default();
            record(e, SERIALIZABLE_KILL, 0, &log);
            record(e, CONSTRAINT_DESTRUCT, 0, &log);
            let this = e.mem.alloc(0x10);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00cc_5930, shape_actions::bhkstiffspringconstraint::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object + 0xc, 7);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_stiff_spring_constraint_create_clone() {
        Diff::new(entry!(0x00cc_5b90, shape_actions::bhkstiffspringconstraint::bhk_stiff_spring_constraint_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let clone = e.mem.alloc(0x10);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, CONSTRAINT_COPY_MEMBERS, 0, &log);
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x77);
                args![0x5000u32, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_stiff_spring_constraint_create_cinfo() {
        Diff::new(entry!(0x00cc_5c70, shape_actions::bhkstiffspringconstraint::bhk_stiff_spring_constraint_create_cinfo(Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);

                let block = e.mem.alloc(0x20);
                let log: Calls = Rc::default();
                record(e, POOL_ALLOCATE, block, &log);
                record(e, CONSTRAINT_COPY_CINFO, 0, &log);
                let this = e.mem.alloc(0x10);
                let created = e.mem.alloc(4);
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x77);
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_stiff_spring_constraint_cinfo_load_binary() {
        Diff::new(entry!(
            0x00cc_5d40,
            shape_actions::bhkstiffspringconstraint::hk_stiff_spring_constraint_cinfo_load_binary(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, CINFO_LOAD_BINARY, 0, &log);
            record(e, CINFO_SAVE_BINARY, 0, &log);
            let stream = stream_fixture(e, &log);
            let _io = e.mem.u32(stream + 0x24c);
            let data = e.mem.alloc(0x50);
            let cinfo = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 4, data);
            args![cinfo, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkmoppbvtreeshape {
    use super::{record, ret, stream_fixture, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const BV_TREE_DESTRUCT: u32 = 0x00ca_4da0;
    const COUNT_MOPP: u32 = 0x0126_8654;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;

    const BV_TREE_LINK_OBJECT: u32 = 0x00ca_4f00;
    const BV_TREE_REGISTER_STREAMABLES: u32 = 0x00ca_4f40;
    const SHAPE_IS_EQUAL: u32 = 0x00c8_bf40;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MOPP_BASE_CONSTRUCT: u32 = 0x00d5_44f0;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const BV_TREE_COPY_CINFO: u32 = 0x00ca_4e10;
    fn wrapper(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let shape = e.mem.alloc(0x50);
        e.mem.set_u32(this + 8, shape);
        (this, shape)
    }

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const BV_TREE_COPY_MEMBERS: u32 = 0x00ca_4e50;
    const SERIALIZABLE_LOAD_CINFO: u32 = 0x00c8_7710;

    const BV_TREE_SAVE_BINARY: u32 = 0x00ca_4f80;
    const STREAM_SAVE_WORD: u32 = 0x00cf_0dc0;
    #[test]
    fn bhk_mopp_bv_tree_shape_destruct() {
        Diff::new(entry!(
            0x00cc_9c60,
            shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_destruct(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(COUNT_MOPP, 2u32);
            let log: Calls = Rc::default();
            record(e, SERIALIZABLE_KILL, 0, &log);
            record(e, BV_TREE_DESTRUCT, 0, &log);
            let this = e.mem.alloc(0x14);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_link_object() {
        Diff::new(entry!(
            0x00cc_9cd0,
            shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_link_object(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, BV_TREE_LINK_OBJECT, 0, &log);
            record(e, BV_TREE_REGISTER_STREAMABLES, 0, &log);
            record(e, SHAPE_IS_EQUAL, 0x1_0001, &log);
            args![0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_register_streamables() {
        Diff::new(entry!(0x00cc_9ce0, shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_register_streamables(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, BV_TREE_REGISTER_STREAMABLES, 0x101, &log);
                args![0x11u32, 0x21u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructs_the_scaled_shape_and_takes_a_reference() {
        Diff::new(entry!(0x00cc_9d00, shape_actions::bhkmoppbvtreeshape::constructs_the_scaled_shape_and_takes_a_reference(Ptr, u32, u32, u32) -> Ptr))

            .goes_by_address(&[0x00d5_44f0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, MOPP_BASE_CONSTRUCT, 0, &log);
                record(e, ADD_REFERENCE, 0, &log);
                let this = e.mem.alloc(0x50);
                args![this, 1u32, 2u32, 0x7000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cc_9dd0, shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00cc_9c60]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, 0x00cc_9c60, 0, &log);
                record(e, SIZED_DELETE, 0, &log);
                args![0x40u32, 0xfffe_u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00cc_9df0,
            shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_copy_cinfo(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, BV_TREE_COPY_CINFO, 0, &log);
            let (this, shape) = wrapper(e, &[]);
            let source = e.mem.alloc(0x20);
            let code = e.mem.alloc(0x20);
            e.mem.set_f32(source + 0x10, 3.0);
            e.mem.set_f32(code + 0x10, 2.0);
            e.mem.set_u32(shape + 0x14, source);
            e.mem.set_u32(shape + 0x40, code);
            let info = e.mem.alloc(0x10);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_object_and_counts_it() {
        Diff::new(entry!(0x00cc_9e60, shape_actions::bhkmoppbvtreeshape::builds_the_object_and_counts_it() -> u32))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let object = e.mem.alloc(0x14);
                e.mem.set_u32(object + 0xc, 3);
                e.mem.set_u32(object + 0x10, 4);
                let log: Calls = Rc::default();
                record(e, ALLOCATE, object, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_copy_members() {
        Diff::new(entry!(
            0x00cc_9f10,
            shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_copy_members(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, ADD_REFERENCE, 0, &log);
            record(e, BV_TREE_COPY_MEMBERS, 0, &log);
            let info = e.mem.alloc(0x10);
            e.mem.set_f32(info + 0xc, 4.0);
            e.mem.set_u32(info + 8, 0x7000);
            e.register_double(0x0900_0040, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0040)]);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 0.5);
            args![this, 0x8000u32, process].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word() {
        Diff::new(entry!(0x00cc_9f60, shape_actions::bhkmoppbvtreeshape::load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, SERIALIZABLE_LOAD_CINFO, 0, &log);
                let info = e.mem.alloc(0x10);
                record(e, 0x0900_0044, 0x10, &log);
                e.register_double(0x0900_0048, move |_, _| ret(info));
                let this = vobject(e, 0x14, &[(0xa8, 0x0900_0044), (0xb4, 0x0900_0048)]);
                let stream = stream_fixture(e, &log);
                e.mem.set_u32(stream + 4, 6);
                e.mem.set_u32(info + 0xc, 0x0102_0304);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_save_binary() {
        Diff::new(entry!(
            0x00cc_a130,
            shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_save_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cf_0dc0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, BV_TREE_SAVE_BINARY, 0, &log);
            record(e, STREAM_SAVE_WORD, 0, &log);
            record(e, 0x0900_0050, 0, &log);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 8, 0x7700);
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            let created = Rc::new(std::cell::Cell::new(1u8));
            let flag = Rc::clone(&created);
            e.register_double(0x0900_0048, move |e, a| {
                e.mem.set_u8(a[1], flag.get());
                ret(info)
            });
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0048), (0xa4, 0x0900_0050)]);
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e4, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_construct() {
        Diff::new(entry!(0x00cc_a4e0, shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_construct(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00c8_7c30]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let log: Calls = Rc::default();
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, 0x00cc_a360, 0, &log);
                let this = e.mem.alloc(0x14);
                args![this, 0x9000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkstream {
    use super::{ret, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn scripted_stream(e: &mut Engine, reads: Vec<Vec<u8>>, log: &Calls) -> (u32, u32, Written) {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, READER);
        e.mem.set_u32(io + 0xc, WRITER);
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(reads)));
        let reader_log = Rc::clone(log);
        e.register_double(READER, move |e, a| {
            reader_log.borrow_mut().push((READER, a.to_vec()));
            let chunk = queue.borrow_mut().pop_front().expect("unexpected read");
            assert_eq!(chunk.len() as u32, a[2]);
            e.mem.write(a[1], &chunk);
            ret(a[2])
        });
        let written = Written::default();
        let sink = Rc::clone(&written);
        let writer_log = Rc::clone(log);
        e.register_double(WRITER, move |e, a| {
            writer_log.borrow_mut().push((WRITER, a.to_vec()));
            sink.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        (stream, io, written)
    }
    const READER: u32 = 0x0900_0008;
    const WRITER: u32 = 0x0900_000c;
    type Written = Rc<RefCell<Vec<Vec<u8>>>>;

    #[test]
    fn writes_ten_words_skipping_the_fourth() {
        Diff::new(entry!(
            0x00cf_09a0,
            shape_actions::bhkstream::writes_ten_words_skipping_the_fourth(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let (stream, _io, _written) = scripted_stream(e, vec![], &log);
            let data = e.mem.alloc(0x30);
            for index in 0..12 {
                e.mem.set_u32(data + 4 * index, 0x100 + index);
            }
            args![stream, data].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_stream_save_binary() {
        Diff::new(
            entry!(0x00cf_0cf0, shape_actions::bhkstream::bhk_stream_save_binary(u32, Ptr) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let (stream, _io, _written) = scripted_stream(e, vec![], &log);
            let data = e.mem.alloc(0x40);
            for index in 0..8 {
                e.mem.set_u32(data + 4 * index, 0x200 + index);
            }
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 2);
            args![stream, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_stream_save_binary_ov2() {
        Diff::new(entry!(0x00cf_0dc0, shape_actions::bhkstream::bhk_stream_save_binary_ov2(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                let (stream, _io, _written) = scripted_stream(e, vec![], &log);
                args![stream, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_stream_save_binary_ov3() {
        Diff::new(entry!(0x00cf_0e90, shape_actions::bhkstream::bhk_stream_save_binary_ov3(u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                let (stream, _, _written) = scripted_stream(e, vec![], &log);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(data, 0x0102_0304);
                e.mem.set_u32(data + 4, 0x0a0b_0c0d);
                let array = e.mem.alloc(0x10);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, 2);
                args![stream, array].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkpointtopathconstraint {
    use super::{record, stream_fixture, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{shape_actions, HAVOK};
    use std::rc::Rc;

    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const DATA_SIZE: u32 = 0xe0;

    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    #[test]
    fn hk_point_to_path_constraint_cinfo_load_binary() {
        Diff::new(entry!(
            0x00d8_6520,
            shape_actions::bhkpointtopathconstraint::hk_point_to_path_constraint_cinfo_load_binary(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let stream = stream_fixture(e, &log);
            let _io = e.mem.u32(stream + 0x24c);
            record(e, CINFO_LOAD_BINARY, 0, &log);
            let data = e.mem.alloc(DATA_SIZE);
            let cinfo = e.mem.alloc(0x14);
            e.mem.set_u32(cinfo + 4, data);
            args![cinfo, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_point_to_path_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00d8_65d0,
            shape_actions::bhkpointtopathconstraint::hk_point_to_path_constraint_cinfo_save_binary(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            let stream = stream_fixture(e, &log);
            let _io = e.mem.u32(stream + 0x250);
            record(e, CINFO_SAVE_BINARY, 0, &log);
            let data = e.mem.alloc(DATA_SIZE);
            let cinfo = e.mem.alloc(0x14);
            e.mem.set_u32(cinfo + 4, data);
            args![cinfo, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
