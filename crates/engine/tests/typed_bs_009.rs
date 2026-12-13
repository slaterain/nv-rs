//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
mod bsfurnituremarker_cases {
    use super::*;
    use engine_typed::scene::{bsfurnituremarker, SCENE};
    const LINK_OBJECT_TARGET_00A7B3B0: u32 = 0x00a7_b3b0;
    const REGISTER_STREAMABLES_TARGET_00A7B290: u32 = 0x00a7_b290;
    const HEADING_SCALE: u32 = 0x0101_7b70;
    const EXTRA_DATA_DEFAULT_CONSTRUCTOR: u32 = 0x00a7_b2e0;
    const EXTRA_DATA_DESTRUCTOR: u32 = 0x00a7_b300;
    const SET_NAME: u32 = 0x00a5_b950;
    const NI_NEW: u32 = 0x00aa_13e0;
    const NI_DELETE: u32 = 0x00aa_1460;
    const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
    const FURNITURE_MARKER_RTTI: u32 = 0x0120_31c4;
    const FURNITURE_MARKER_NAME: u32 = 0x0120_31c0;
    const EMPTY_MARK: u32 = 0x0120_31d0;
    const EMPTY_MARK_GUARD: u32 = 0x0120_31e0;
    const ALLOCATE: u32 = 0x00aa_3e40;
    const DEALLOCATE: u32 = 0x00aa_4060;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
    const EXTRA_DATA_IS_EQUAL: u32 = 0x00a7_b3d0;
    const EXTRA_DATA_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
    const SAVE_COUNT: u32 = 0x0044_adf0;
    const SAVE_BYTE: u32 = 0x00a2_9550;
    const THREE_FLOATS_SAVE_BINARY: u32 = 0x00a6_9780;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d510;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const STRINGS_ADD: u32 = 0x0096_a610;
    const MARKS: u32 = 0x0c;
    const MARK_DATA: u32 = 0x10;
    const MARK_COUNT: u32 = 0x18;
    const STREAM_OUTPUT: u32 = 0x250;
    use bsfurnituremarker::FurnitureMark;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c54130_matches() {
            Diff::new(entry!(
                0x00c5_4130,
                bsfurnituremarker::fn_00c54130(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(LINK_OBJECT_TARGET_00A7B3B0, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_furniture_marker_register_streamables_matches() {
            Diff::new(entry!(0x00c5_4150,bsfurnituremarker::bs_furniture_marker_register_streamables(Ptr, Ptr) -> u8)).family(&SCENE).setup(|e,_|{

        // The double sets bit 8 too: only the low byte (AL) is the result.
        e.register(REGISTER_STREAMABLES_TARGET_00A7B290, |_, a| {
            (0x100 | (a[1] & 1)).into_ret()
        });
        let argument=0x2001u32;
args![0x1000u32, argument].to_vec()
}).run().assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c54d60_matches() {
            Diff::new(entry!(0x00c5_4d60,bsfurnituremarker::fn_00c54d60(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod b004_tests {
        use super::*;
        fn mark(e: &mut Engine, offset: [f32; 3], heading: u16, number: u8) -> u32 {
            let m = e.mem.alloc(0x10);
            for (i, v) in offset.iter().enumerate() {
                e.mem.set_u32(m + 4 * i as u32, v.to_bits());
            }
            e.mem.set_u16(m + 0xc, heading);
            e.mem.set_u8(m + 0xe, number);
            m
        }
        fn engine(e: &mut Engine) {
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.map(EMPTY_MARK, 0x14);
        }
        fn array(e: &mut Engine, marks: &[u32], capacity: u16) -> u32 {
            let this = e.mem.alloc(0x10);
            let data = e.mem.alloc(0x10 * u32::from(capacity));
            for (i, m) in marks.iter().enumerate() {
                for k in 0..4 {
                    e.mem
                        .set_u32(data + 16 * i as u32 + 4 * k, e.mem.u32(*m + 4 * k));
                }
            }
            e.mem.set_u32(this + 4, data);
            e.mem.set_u16(this + 8, capacity);
            e.mem.set_u16(this + 0xa, marks.len() as u16);
            e.mem.set_u16(this + 0xc, marks.len() as u16);
            e.mem.set_u16(this + 0xe, 2);
            this
        }

        #[test]
        fn furniture_mark_operator_eq_matches() {
            Diff::new(entry!(
                0x00c5_4cc0,
                bsfurnituremarker::furniture_mark_operator_eq(Ptr<FurnitureMark>, Ptr) -> bool
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let a = mark(e, [1.0, -0.0, 3.0], 5, 2);
                let b = mark(e, [1.0, 0.0, 3.0], 5, 2);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c54bc0_matches() {
            Diff::new(entry!(0x00c5_4bc0,bsfurnituremarker::fn_00c54bc0(u32) -> u32))
                .family(&SCENE)
                .setup(|e, _| {
                    engine(e);

                    args![3u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn ni_t_array_furniture_mark_constructor_matches() {
            Diff::new(entry!(0x00c5_4c50,bsfurnituremarker::ni_t_array_furniture_mark_constructor(Ptr, u16, u16) -> Ptr)).family(&SCENE).setup(|e,_|{

        engine(e);
        let this = e.mem.alloc(0x10);
args![this, 2u32, 1u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn ni_t_array_furniture_mark_set_size_matches() {
            Diff::new(entry!(
                0x00c5_4850,
                bsfurnituremarker::ni_t_array_furniture_mark_set_size(Ptr, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                engine(e);
                let a = mark(e, [1.0, 2.0, 3.0], 7, 1);
                let b = mark(e, [4.0, 5.0, 6.0], 8, 2);
                let this = array(e, &[a, b], 2);
                let _old = e.mem.u32(this + 4);
                // Same capacity: nothing.

                args![this, 2u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn ni_t_array_furniture_mark_set_at_matches() {
            Diff::new(entry!(
                0x00c5_4a30,
                bsfurnituremarker::ni_t_array_furniture_mark_set_at(Ptr, u32, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                engine(e);
                e.mem.set_u32(EMPTY_MARK_GUARD, 0);
                e.mem.set_u16(EMPTY_MARK + 0xc, 0x5555);
                let full = mark(e, [1.0, 2.0, 3.0], 7, 1);
                let _empty = mark(e, [0.0, 0.0, 0.0], 0, 0);
                let this = array(e, &[], 4);
                args![this, 1u32, full].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn ni_t_array_furniture_mark_add_matches() {
            Diff::new(entry!(0x00c5_4b70,bsfurnituremarker::ni_t_array_furniture_mark_add(Ptr, Ptr) -> u32)).family(&SCENE).setup(|e,_|{

        engine(e);
        let a = mark(e, [1.0, 2.0, 3.0], 7, 1);
        let this = array(e, &[a], 1);
args![this, a].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_furniture_marker_constructor_matches() {
            Diff::new(
                entry!(0x00c5_3f10,bsfurnituremarker::bs_furniture_marker_constructor(Ptr) -> Ptr),
            )
            .family(&SCENE)
            .setup(|e, _| {
                engine(e);
                e.map(FURNITURE_MARKER_NAME, 4);
                e.mem.set_u32(FURNITURE_MARKER_NAME, 0x4321);
                e.register(EXTRA_DATA_DEFAULT_CONSTRUCTOR, |_, a| a[0].into_ret());
                e.register(EXTRA_DATA_DESTRUCTOR, |_, _| Ret::default());
                e.register(SET_NAME, |_, _| Ret::default());
                e.register(NI_DELETE, |_, _| Ret::default());
                let this = e.mem.alloc(0x1c);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_furniture_marker_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00c5_47e0,bsfurnituremarker::bs_furniture_marker_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&SCENE).setup(|e,_|{

        engine(e);
        e.map(FURNITURE_MARKER_NAME, 4);
        e.mem.set_u32(FURNITURE_MARKER_NAME, 0x4321);
        e.register(EXTRA_DATA_DEFAULT_CONSTRUCTOR, |_, a| a[0].into_ret());
        e.register(EXTRA_DATA_DESTRUCTOR, |_, _| Ret::default());
        e.register(SET_NAME, |_, _| Ret::default());
        e.register(NI_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);

        e.mem.set_u32(this + 0x10, 0x7700);

args![this, 1u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn fn_00c54210_matches() {
            Diff::new(entry!(0x00c5_4210,bsfurnituremarker::fn_00c54210() -> u32))
                .family(&SCENE)
                .setup(|e, _| {
                    engine(e);
                    e.map(FURNITURE_MARKER_NAME, 4);
                    e.mem.set_u32(FURNITURE_MARKER_NAME, 0x4321);
                    e.register(EXTRA_DATA_DEFAULT_CONSTRUCTOR, |_, a| a[0].into_ret());
                    e.register(EXTRA_DATA_DESTRUCTOR, |_, _| Ret::default());
                    e.register(SET_NAME, |_, _| Ret::default());
                    e.register(NI_DELETE, |_, _| Ret::default());
                    let this = e.mem.alloc(0x1c);

                    e.mem.set_u32(this + 0x10, 0x7700);

                    let block = e.mem.alloc(0x1c);
                    e.register_double(NI_NEW, move |_, _| block.into_ret());

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_furniture_marker_find_matches() {
            Diff::new(entry!(0x00c5_4400,bsfurnituremarker::bs_furniture_marker_find(Ptr) -> u32))
                .setup(|e, _| {
                    engine(e);
                    e.map(FURNITURE_MARKER_NAME, 4);
                    e.mem.set_u32(FURNITURE_MARKER_NAME, 0x4321);
                    let data = e.mem.alloc(4);
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable + 8, 0x00aa_0009);
                    e.mem.set_u32(data, vtable);
                    let other = e.mem.alloc(8);
                    for (rtti, found) in [(FURNITURE_MARKER_RTTI, true), (other, false)] {
                        e.register_double(0x00aa_0009, move |_, _| rtti.into_ret());
                        e.register_double(GET_EXTRA_DATA, move |_, _a| data.into_ret());
                        let _want = if found { data } else { 0 };
                    }
                    args![0u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c546c0_matches() {
            Diff::new(entry!(0x00c5_46c0, bsfurnituremarker::fn_00c546c0()))
                .setup(|e, _| {
                    engine(e);
                    e.map(FURNITURE_MARKER_NAME, 4);
                    e.mem.set_u32(FURNITURE_MARKER_NAME, 0x4321);
                    let data = e.mem.alloc(4);
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable + 8, 0x00aa_0009);
                    e.mem.set_u32(data, vtable);
                    let other = e.mem.alloc(8);
                    for (rtti, found) in [(FURNITURE_MARKER_RTTI, true), (other, false)] {
                        e.register_double(0x00aa_0009, move |_, _| rtti.into_ret());
                        e.register_double(GET_EXTRA_DATA, move |_, _a| data.into_ret());
                        let _want = if found { data } else { 0 };
                    }

                    // The name initializer and destructor.
                    e.map(FIXED_STRING_EMPTY, 4);
                    e.mem.set_u32(FIXED_STRING_EMPTY, 0x4444);
                    e.register(FIXED_STRING_CREATE, |_, _| 0x8008u32.into_ret());
                    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c54760_matches() {
            Diff::new(entry!(0x00c5_4760, bsfurnituremarker::fn_00c54760()))
                .setup(|e, _| {
                    engine(e);
                    e.map(FURNITURE_MARKER_NAME, 4);
                    e.mem.set_u32(FURNITURE_MARKER_NAME, 0x4321);
                    let data = e.mem.alloc(4);
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable + 8, 0x00aa_0009);
                    e.mem.set_u32(data, vtable);
                    let other = e.mem.alloc(8);
                    for (rtti, found) in [(FURNITURE_MARKER_RTTI, true), (other, false)] {
                        e.register_double(0x00aa_0009, move |_, _| rtti.into_ret());
                        e.register_double(GET_EXTRA_DATA, move |_, _a| data.into_ret());
                        let _want = if found { data } else { 0 };
                    }

                    // The name initializer and destructor.
                    e.map(FIXED_STRING_EMPTY, 4);
                    e.mem.set_u32(FIXED_STRING_EMPTY, 0x4444);
                    e.register(FIXED_STRING_CREATE, |_, _| 0x8008u32.into_ret());
                    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
                    e.call(0x00c5_46c0, &args![]);
                    let _string = e.mem.u32(FURNITURE_MARKER_NAME);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n066_tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn word(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }
        fn marker(e: &mut Engine, numbers: &[u8]) -> u32 {
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(8 * 16);
            for (i, number) in numbers.iter().enumerate() {
                let mark = data + 16 * i as u32;
                e.mem.set_f32(mark, i as f32);
                e.mem.set_u16(mark + 0xc, 1500 + i as u16);
                e.mem.set_u8(mark + 0xe, *number);
            }
            e.mem.set_u32(this + MARK_DATA, data);
            e.mem.set_u16(this + MARKS + 8, 8);
            e.mem.set_u16(this + MARKS + 0xa, numbers.len() as u16);
            e.mem.set_u16(this + MARK_COUNT, numbers.len() as u16);
            this
        }

        #[test]
        fn ni_stream_save_binary_unsigned_short_matches() {
            Diff::new(entry!(
                0x00a3_03a0,
                bsfurnituremarker::ni_stream_save_binary_unsigned_short(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                const WRITE: u32 = 0x0100_0040;

                e.register(WRITE, |_e, a| word(a[2]));
                let output = e.mem.alloc(0x10);
                e.mem.set_u32(output + 4, 0x10);
                e.mem.set_u32(output + 0xc, WRITE);
                let stream = e.mem.alloc(0x260);
                e.mem.set_u32(stream + STREAM_OUTPUT, output);

                args![stream, 0x5000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_furniture_marker_save_binary_matches() {
            Diff::new(entry!(
                0x00c5_4170,
                bsfurnituremarker::bs_furniture_marker_save_binary(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                const WRITE: u32 = 0x0100_0040;

                e.register(EXTRA_DATA_SAVE_BINARY, |_, _| Ret::default());
                e.register(SAVE_COUNT, |e, a| word(e.mem.u32(a[1])));
                e.register(THREE_FLOATS_SAVE_BINARY, |_, _| Ret::default());
                e.register(SAVE_BYTE, |_, _| Ret::default());
                e.register(WRITE, |_, a| word(a[2]));
                let output = e.mem.alloc(0x10);
                e.mem.set_u32(output + 0xc, WRITE);
                let stream = e.mem.alloc(0x260);
                e.mem.set_u32(stream + STREAM_OUTPUT, output);
                let this = marker(e, &[4, 9]);
                let _data = e.mem.u32(this + MARK_DATA);

                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_furniture_marker_is_equal_matches() {
            Diff::new(
                entry!(0x00c5_41e0,bsfurnituremarker::bs_furniture_marker_is_equal(Ptr, Ptr) -> u8),
            )
            .family(&SCENE)
            .setup(|e, _| {
                e.register(EXTRA_DATA_IS_EQUAL, |_, a| word(a[1] & 0xff));
                args![0x1000u32, 0x2002u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_furniture_marker_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c5_42a0,
                bsfurnituremarker::bs_furniture_marker_get_viewer_strings(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.map(FURNITURE_MARKER_RTTI, 4);
                e.set_global(FURNITURE_MARKER_RTTI, 0x0555_0000u32);
                e.map(HEADING_SCALE, 8);
                e.set_global(HEADING_SCALE, 1000.0f64);
                e.register(EXTRA_DATA_GET_VIEWER_STRINGS, |_, _| Ret::default());
                e.register(NI_GET_VIEWER_STRING, |_, _| word(0x7000_0001));
                e.register(NI_GET_VIEWER_STRING_INT, |_, a| word(0x6000_0000 | a[1]));
                e.register(NI_GET_VIEWER_STRING_FLOAT, |_, a| word(a[1]));
                e.register(POINT_GET_VIEWER_STRING, |_, a| word(a[0]));
                let added = Rc::new(RefCell::new(vec![]));
                let seen = added.clone();
                e.register_double(STRINGS_ADD, move |e, a| {
                    seen.borrow_mut().push(e.mem.u32(a[1]));
                    Ret::default()
                });
                let this = marker(e, &[4]);
                let _data = e.mem.u32(this + MARK_DATA);
                args![this, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c54490_matches() {
            Diff::new(entry!(
                0x00c5_4490,
                bsfurnituremarker::fn_00c54490(Ptr, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.map(EMPTY_MARK, 0x14);
                let this = marker(e, &[1, 5, 9]);
                let mark = e.mem.alloc(16);
                e.mem.set_f32(mark, 42.0);
                e.mem.set_u8(mark + 0xe, 5);
                args![this, mark].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c54810_matches() {
            Diff::new(entry!(0x00c5_4810, bsfurnituremarker::fn_00c54810(Ptr)))
                .family(&SCENE)
                .setup(|e, _| {
                    e.register(DEALLOCATE, |_, _| Ret::default());
                    let array = e.mem.alloc(0x10);
                    e.mem.set_u32(array + 4, 0x7777);

                    args![array].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn ni_t_object_array_furniture_mark_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00c5_4d70,bsfurnituremarker::ni_t_object_array_furniture_mark_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&SCENE).setup(|e,_|{

        e.register(DEALLOCATE, |_, _| Ret::default());
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, 0x7777);

        e.call(0x00c5_4810, &args![array]);

args![array, 1u32].to_vec()
}).run().assert_same();
        }
    }
}
mod bsmasterparticlesystem_cases {
    use super::*;
    use engine_typed::particles::{bsmasterparticlesystem, PARTICLES};
    const NI_NEW: u32 = 0x00aa_13e0;
    const CONSTRUCTOR_00C5DA70: u32 = 0x00c5_da70;
    const NODE_LOAD_BINARY: u32 = 0x00a5_dd40;
    const STREAM_LOAD_SHORT_00A30370: u32 = 0x00a3_0370;
    const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
    const NODE_LINK_OBJECT: u32 = 0x00a5_e9d0;
    const STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    const ARRAY_SET_SIZE_00C4C920: u32 = 0x00c4_c920;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const ARRAY_SET_AT_0096AE90: u32 = 0x0096_ae90;
    const OBJECT_NET_POST_LINK_OBJECT: u32 = 0x00a5_c6a0;
    const UPDATE_PARTICLE_SYSTEM_LIST: u32 = 0x00c5_de70;
    use bsmasterparticlesystem::BSMasterParticleSystem;
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c5ec90_matches() {
            Diff::new(entry!(0x00c5_ec90,bsmasterparticlesystem::fn_00c5ec90(Ptr) -> u32))
                .family(&PARTICLES)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod master_tests {
        use super::*;
        fn word(value: u32) -> Ret {
            Ret {
                eax: value,
                ..Ret::default()
            }
        }
        fn system(e: &mut Engine) -> Ptr<BSMasterParticleSystem> {
            e.new_object::<BSMasterParticleSystem>()
        }
        fn stream(e: &mut Engine, version: u32) -> u32 {
            let stream = e.mem.alloc(8);
            e.mem.set_u32(stream + 4, version);
            stream
        }

        #[test]
        fn fn_00c5e5a0_matches() {
            Diff::new(entry!(0x00c5_e5a0,bsmasterparticlesystem::fn_00c5e5a0() -> Ptr))
                .family(&PARTICLES)
                .setup(|e, _| {
                    e.register(NI_NEW, |_, _a| word(0x7000));
                    e.register(CONSTRUCTOR_00C5DA70, |_, a| word(a[0]));
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_master_particle_system_load_binary_matches() {
            Diff::new(entry!(
                0x00c5_e620,
                bsmasterparticlesystem::bs_master_particle_system_load_binary(
                    Ptr<BSMasterParticleSystem>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = system(e);
                for callee in [
                    NODE_LOAD_BINARY,
                    STREAM_LOAD_SHORT_00A30370,
                    STREAM_READ_MULTIPLE_LINK_IDS,
                ] {
                    e.register(callee, |_, _| Ret::default());
                }
                let new = stream(e, 0x10);

                args![this, new].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_master_particle_system_link_object_matches() {
            Diff::new(entry!(
                0x00c5_e660,
                bsmasterparticlesystem::bs_master_particle_system_link_object(
                    Ptr<BSMasterParticleSystem>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = system(e);
                e.register(NODE_LINK_OBJECT, |_, _| Ret::default());
                e.register(STREAM_GET_NUMBER_OF_LINK_IDS, |_, _| word(2));
                e.register(ARRAY_SET_SIZE_00C4C920, |_, _| Ret::default());
                e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, {
                    let mut next = 0x110;
                    move |_, _| {
                        next += 0x110;
                        word(next)
                    }
                });
                e.register(ARRAY_SET_AT_0096AE90, |e, a| word(e.mem.u32(a[2])));
                let new = stream(e, 0x10);

                args![this, new].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_master_particle_system_post_link_object_matches() {
            Diff::new(entry!(
                0x00c5_e6f0,
                bsmasterparticlesystem::bs_master_particle_system_post_link_object(
                    Ptr<BSMasterParticleSystem>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .setup(|e, _| {
                let this = system(e);
                e.register(OBJECT_NET_POST_LINK_OBJECT, |_, _| Ret::default());
                e.register(UPDATE_PARTICLE_SYSTEM_LIST, |_, _| Ret::default());
                let old = stream(e, 0xf);

                args![this, old].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsmultibound_cases {
    use super::*;
    use engine_typed::multibound::{bsmultibound, MULTIBOUND};
    const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
    const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
    const NI_OBJECT_COPY_MEMBERS: u32 = 0x00a5_d450;
    const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
    const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
    const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
    const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
    const STREAM_AFTER_LOAD: u32 = 0x00a6_45b0;
    const NI_STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const LINK_STUB: u32 = 0x00a8_9af0;
    const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const OPERATOR_DELETE_SIZED: u32 = 0x00aa_1460;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const SLOT_CREATE_CLONE: u32 = 0x48;
    const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
    const SLOT_STREAM_SAVE_LINK: u32 = 0x30;
    use bsmultibound::BSMultiBound;
    mod tests {
        use super::*;
        fn test_engine(e: &mut Engine) {
            // The callees outside this file.
            for addr in [
                NI_OBJECT_CONSTRUCT,
                NI_OBJECT_DESTRUCT,
                NI_OBJECT_COPY_MEMBERS,
                NI_OBJECT_LOAD_BINARY,
                NI_OBJECT_GET_VIEWER_STRINGS,
                STREAM_AFTER_LOAD,
                LINK_STUB,
                NI_STREAM_GET_OBJECT_FROM_LINK_ID,
                NI_OBJECT_REGISTER_STREAMABLES,
                NI_OBJECT_IS_EQUAL,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            // The `NiPointer` assignment: stores the pointer into the holder.
            e.register(NI_POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(OPERATOR_NEW, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(OPERATOR_DELETE_SIZED, |_, _| Ret::default());
            // The imports are only resolved with the exe mapped: stand in for the
            // two interlocked counters (they return the new value).
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
        }
        fn shape_with(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr {
            let mut table = vec![0u32; 0x40];
            for (slot, target) in slots {
                table[(*slot / 4) as usize] = *target;
            }
            e.put_vtable(FAKE_VTABLE, &table);
            let shape = Ptr::new(e.mem.alloc(0x10));
            e.mem.set_u32(shape.addr(), FAKE_VTABLE);
            e.mem.set_u32(shape.addr() + 4, 1);
            shape
        }
        const FAKE_VTABLE: u32 = 0x7000_0000;

        #[test]
        fn bs_multi_bound_bs_multi_bound_matches() {
            Diff::new(entry!(
                0x00c3_5e00,
                bsmultibound::bs_multi_bound_bs_multi_bound(Ptr<BSMultiBound>) -> Ptr<BSMultiBound>
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();
                e.set(object, BSMultiBound::uiBoundFrameCount, 9);
                e.set(object, BSMultiBound::spShape, Ptr::new(0x1234));

                args![object].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c35eb0_matches() {
            Diff::new(entry!(
                0x00c3_5eb0,
                bsmultibound::fn_00c35eb0(Ptr<BSMultiBound>)
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();
                let shape = shape_with(e, &[]);
                e.set(object, BSMultiBound::spShape, shape);

                args![object].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_create_clone_matches() {
            Diff::new(entry!(
                0x00c3_5f50,
                bsmultibound::bs_multi_bound_create_clone(
                    Ptr<BSMultiBound>,
                    u32,
                ) -> Ptr<BSMultiBound>
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let source: Ptr<BSMultiBound> = e.new_object();

                // The source has a shape whose CreateClone returns a fixed object.
                let shape = shape_with(e, &[(SLOT_CREATE_CLONE, 0x00de_0002)]);
                e.register(0x00de_0002, |_, _| Ret {
                    eax: 0xCAFE_0000,
                    ..Ret::default()
                });
                e.set(source, BSMultiBound::spShape, shape);
                args![source, 77u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_load_binary_matches() {
            Diff::new(entry!(
                0x00c3_6040,
                bsmultibound::bs_multi_bound_load_binary(Ptr<BSMultiBound>, Ptr)
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();

                args![object, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_link_object_matches() {
            Diff::new(entry!(
                0x00c3_6070,
                bsmultibound::bs_multi_bound_link_object(Ptr<BSMultiBound>, Ptr)
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                e.register(NI_STREAM_GET_OBJECT_FROM_LINK_ID, |_, _| Ret {
                    eax: 0x5500,
                    ..Ret::default()
                });
                let object: Ptr<BSMultiBound> = e.new_object();

                args![object, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_register_streamables_matches() {
            Diff::new(entry!(
                0x00c3_60a0,
                bsmultibound::bs_multi_bound_register_streamables(Ptr<BSMultiBound>, Ptr) -> bool
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();
                let shape = shape_with(e, &[(SLOT_REGISTER_STREAMABLES, 0x00de_0003)]);
                e.register(0x00de_0003, |_, _| Ret::default());
                e.set(object, BSMultiBound::spShape, shape);

                // The base class refuses: no shape call, result false.

                args![object, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_save_binary_matches() {
            Diff::new(entry!(
                0x00c3_60f0,
                bsmultibound::bs_multi_bound_save_binary(Ptr<BSMultiBound>, Ptr)
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();
                e.set(object, BSMultiBound::spShape, Ptr::new(0x6600));
                // The stream object, with its own vtable.
                let stream = shape_with(e, &[(SLOT_STREAM_SAVE_LINK, 0x00de_0004)]);
                e.register(0x00de_0004, |_, _| Ret::default());

                args![object, stream].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_is_equal_matches() {
            Diff::new(entry!(
                0x00c3_6130,
                bsmultibound::bs_multi_bound_is_equal(Ptr<BSMultiBound>, Ptr<BSMultiBound>) -> bool
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                // The base reports "not equal"; the result is overwritten anyway.
                e.register(NI_OBJECT_IS_EQUAL, |_, _| Ret::default());
                let a: Ptr<BSMultiBound> = e.new_object();
                let b: Ptr<BSMultiBound> = e.new_object();
                for object in [a, b] {
                    e.set(object, BSMultiBound::spShape, Ptr::new(0x100));
                    e.set(object, BSMultiBound::uiBoundFrameCount, 4);
                }
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c361a0_matches() {
            Diff::new(entry!(0x00c3_61a0,bsmultibound::fn_00c361a0() -> Ptr<BSMultiBound>))
                .family(&MULTIBOUND)
                .setup(|e, _| {
                    test_engine(e);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c36220_matches() {
            Diff::new(entry!(
                0x00c3_6220,
                bsmultibound::fn_00c36220(Ptr<BSMultiBound>, Ptr)
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();

                args![object, 0x8000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_q_point_within_matches() {
            Diff::new(entry!(
                0x00c3_6240,
                bsmultibound::bs_multi_bound_q_point_within(Ptr<BSMultiBound>, Ptr) -> bool
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();
                args![object, 0x9000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c3_6290,
                bsmultibound::bs_multi_bound_scalar_deleting_destructor(
                    Ptr<BSMultiBound>,
                    u32,
                )
                    -> Ptr<BSMultiBound>
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();

                args![object, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c362c0_matches() {
            Diff::new(entry!(0x00c3_62c0, bsmultibound::fn_00c362c0(Ptr)))
                .family(&MULTIBOUND)
                .setup(|e, _| {
                    test_engine(e);
                    let holder: Ptr = Ptr::new(e.mem.alloc(4));
                    // Empty holder: nothing happens.

                    args![holder].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_multi_bound_get_rtti_matches() {
            Diff::new(entry!(
                0x00c3_6300,
                bsmultibound::bs_multi_bound_get_rtti(Ptr<BSMultiBound>) -> u32
            ))
            .family(&MULTIBOUND)
            .setup(|e, _| {
                test_engine(e);
                let object: Ptr<BSMultiBound> = e.new_object();
                args![object].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsmultiboundaabb_cases {
    use super::*;
    use engine_typed::multibound::{bsmultiboundaabb, MULTIBOUND};
    const SHAPE_CONSTRUCT: u32 = 0x00c4_f980;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c4_f9b0;
    const SHAPE_LOAD_BINARY: u32 = 0x00c4_f9f0;
    const SHAPE_SAVE_BINARY: u32 = 0x00c4_fa60;
    const SHAPE_IS_EQUAL: u32 = 0x00c4_fa80;
    const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c4_fab0;
    const POINT_LOAD_BINARY: u32 = 0x00a5_9be0;
    const POINT_SAVE_BINARY: u32 = 0x00a6_9780;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const TYPE_NAME_WORD: u32 = 0x0120_2820;
    const ADD_VIEWER_STRING: u32 = 0x0096_a610;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const FABS: u32 = 0x00ec_6cde;
    const POINT_ADD: u32 = 0x0043_9e90;
    const POINT_SUBTRACT: u32 = 0x0043_9ef0;
    const POINT_SCALE: u32 = 0x0045_bb20;
    const POINT_LENGTH: u32 = 0x0045_7990;
    const UNIT_AXES: [u32; 3] = [0x011a_946c, 0x011a_9478, 0x011a_9484];
    const GET_TRI_LIST: u32 = 0x00a7_b850;
    const ZERO: u32 = 0x0101_2060;
    const TOLERANCE: u32 = 0x0101_6408;
    const LINE_COLOR: u32 = 0x011a_9be0;
    const SLOT_TYPE: u32 = 0x8c;
    const SLOT_CHECK_BOUND_SPHERE: u32 = 0x98;
    const SLOT_GET_NI_BOUND: u32 = 0xa4;
    const SLOT_SET_CENTER: u32 = 0xb8;
    use bsmultiboundaabb::BSMultiBoundAABB;
    mod tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn ret(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }
        fn word(a: &[u32], index: usize) -> f32 {
            f32::from_bits(a[index])
        }
        fn engine(e: &mut Engine) {
            e.map(ZERO, 8);
            e.set_global(ZERO, 0.0f64);
            e.map(TOLERANCE, 8);
            e.set_global(TOLERANCE, 0.01f64);
            e.map(UNIT_AXES[0], 0x24);
            e.mem.set_f32(UNIT_AXES[0], 1.0);
            e.mem.set_f32(UNIT_AXES[1] + 4, 1.0);
            e.mem.set_f32(UNIT_AXES[2] + 8, 1.0);
            e.register(FABS, |_, a| Ret {
                st0: f64::from_bits(a[0] as u64 | (a[1] as u64) << 32).abs(),
                ..Ret::default()
            });
            e.register(POINT_ADD, |e, a| {
                for axis in 0..3 {
                    let value = e.mem.f32(a[0] + 4 * axis) + e.mem.f32(a[2] + 4 * axis);
                    e.mem.set_f32(a[1] + 4 * axis, value);
                }
                ret(a[1])
            });
            e.register(POINT_SUBTRACT, |e, a| {
                for axis in 0..3 {
                    let value = e.mem.f32(a[0] + 4 * axis) - e.mem.f32(a[2] + 4 * axis);
                    e.mem.set_f32(a[1] + 4 * axis, value);
                }
                ret(a[1])
            });
            e.register(POINT_SCALE, |e, a| {
                for axis in 0..3 {
                    let value = e.mem.f32(a[0] + 4 * axis) * word(a, 2);
                    e.mem.set_f32(a[1] + 4 * axis, value);
                }
                ret(a[1])
            });
            e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
            e.register(SHAPE_CONSTRUCT, |_, _| ret(0));
            e.register(SHAPE_COPY_MEMBERS, |_, _| ret(0));
        }
        fn aabb(e: &mut Engine, center: [f32; 3], half: [f32; 3]) -> Ptr<BSMultiBoundAABB> {
            let this: Ptr<BSMultiBoundAABB> = e.new_object();
            e.mem.set_u32(this.addr(), TEST_VTABLE);
            for axis in 0..3u32 {
                e.mem
                    .set_f32(this.addr() + 0xc + 4 * axis, center[axis as usize]);
                e.mem
                    .set_f32(this.addr() + 0x18 + 4 * axis, half[axis as usize]);
            }
            this
        }
        fn sphere(e: &mut Engine, values: [f32; 4]) -> Ptr {
            let at = e.mem.alloc(16);
            for (index, value) in values.iter().enumerate() {
                e.mem.set_f32(at + 4 * index as u32, *value);
            }
            Ptr::new(at)
        }
        fn test_vtable(e: &mut Engine, slots: &[(u32, u32)]) {
            let mut table = vec![0u32; 0x30];
            for (slot, target) in slots {
                table[(*slot / 4) as usize] = *target;
            }
            e.put_vtable(TEST_VTABLE, &table);
        }
        fn bound_of_kind(
            e: &mut Engine,
            center: [f32; 3],
            half: [f32; 3],
            kind: u32,
        ) -> (Ptr<BSMultiBoundAABB>, Ptr) {
            let shape = aabb(e, center, half);
            e.register_double(TYPE_DOUBLE, move |_, _| ret(kind));
            test_vtable(
                e,
                &[
                    (SLOT_TYPE, TYPE_DOUBLE),
                    (SLOT_GET_NI_BOUND, NI_BOUND_DOUBLE),
                    (SLOT_CHECK_BOUND_SPHERE, CHECK_SPHERE_DOUBLE),
                ],
            );
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(bound + 0xc, shape.addr());
            (shape, Ptr::new(bound))
        }
        fn geometry(e: &mut Engine, vertices: u32) -> (Ptr, u32, u32, u32) {
            let geometry = e.mem.alloc(0xc0);
            let data = e.mem.alloc(0x50);
            let positions = e.mem.alloc(12 * vertices);
            let colors = e.mem.alloc(16 * vertices);
            let flags = e.mem.alloc(vertices);
            e.mem.set_u32(geometry + 0xb8, data);
            e.mem.set_u32(data + 0x20, positions);
            e.mem.set_u32(data + 0x28, colors);
            e.mem.set_u32(data + 0x40, flags);
            (Ptr::new(geometry), positions, colors, flags)
        }
        const TEST_VTABLE: u32 = 0x7000_0000;
        const TYPE_DOUBLE: u32 = 0x7000_1000;
        const NI_BOUND_DOUBLE: u32 = 0x7000_1010;
        const CHECK_SPHERE_DOUBLE: u32 = 0x7000_1020;
        const SET_CENTER_DOUBLE: u32 = 0x7000_1030;

        #[test]
        fn bs_multi_bound_aabb_bs_multi_bound_aabb_matches() {
            Diff::new(entry!(
                0x00c3_7ec0,
                bsmultiboundaabb::bs_multi_bound_aabb_bs_multi_bound_aabb(
                    Ptr<BSMultiBoundAABB>,
                )
                    -> Ptr<BSMultiBoundAABB>
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this: Ptr<BSMultiBoundAABB> = e.new_object();

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c381a0_matches() {
            Diff::new(entry!(0x00c3_81a0,bsmultiboundaabb::fn_00c381a0() -> Ptr<BSMultiBoundAABB>))
                .family_with_doubles(&MULTIBOUND)
                .setup(|e, _| {
                    engine(e);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_create_clone_matches() {
            Diff::new(entry!(
                0x00c3_7ee0,
                bsmultiboundaabb::bs_multi_bound_aabb_create_clone(
                    Ptr<BSMultiBoundAABB>,
                    u32,
                )
                    -> Ptr<BSMultiBoundAABB>
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let centers = Rc::new(RefCell::new(vec![]));
                let log = centers.clone();
                e.register_double(SET_CENTER_DOUBLE, move |_, a| {
                    log.borrow_mut().push((a[0], a[1]));
                    ret(0)
                });
                // The clone gets the real vtable from its constructor.
                let mut table = vec![0u32; 0x30];
                table[(SLOT_SET_CENTER / 4) as usize] = SET_CENTER_DOUBLE;
                e.put_vtable(0x0101_e8e4, &table);
                let this = aabb(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);

                args![this, 0x55u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_copy_members_matches() {
            Diff::new(entry!(
                0x00c3_7f70,
                bsmultiboundaabb::bs_multi_bound_aabb_copy_members(
                    Ptr<BSMultiBoundAABB>,
                    Ptr<BSMultiBoundAABB>,
                    u32,
                )
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let seen = Rc::new(RefCell::new(vec![]));
                let log = seen.clone();
                e.register_double(SHAPE_COPY_MEMBERS, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    ret(0)
                });
                let centers = Rc::new(RefCell::new(vec![]));
                let log = centers.clone();
                e.register_double(SET_CENTER_DOUBLE, move |e, a| {
                    log.borrow_mut()
                        .push((a[0], e.mem.f32(a[1]), e.mem.f32(a[1] + 8)));
                    ret(0)
                });
                let this = aabb(e, [1.5, 0.0, -2.0], [7.0, 8.0, 9.0]);
                let target = aabb(e, [0.0; 3], [0.0; 3]);
                test_vtable(e, &[(SLOT_SET_CENTER, SET_CENTER_DOUBLE)]);
                args![this, target, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_load_binary_matches() {
            Diff::new(entry!(
                0x00c3_7fc0,
                bsmultiboundaabb::bs_multi_bound_aabb_load_binary(Ptr<BSMultiBoundAABB>, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                for address in [
                    SHAPE_LOAD_BINARY,
                    SHAPE_SAVE_BINARY,
                    POINT_LOAD_BINARY,
                    POINT_SAVE_BINARY,
                ] {
                    e.register(address, |_, _| ret(0));
                }
                let this = aabb(e, [0.0; 3], [0.0; 3]);

                args![this, Ptr::<()>::new(0x99)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_save_binary_matches() {
            Diff::new(entry!(
                0x00c3_8050,
                bsmultiboundaabb::bs_multi_bound_aabb_save_binary(Ptr<BSMultiBoundAABB>, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                for address in [
                    SHAPE_LOAD_BINARY,
                    SHAPE_SAVE_BINARY,
                    POINT_LOAD_BINARY,
                    POINT_SAVE_BINARY,
                ] {
                    e.register(address, |_, _| ret(0));
                }
                let this = aabb(e, [0.0; 3], [0.0; 3]);

                e.call(0x00c37fc0, &args![this, Ptr::<()>::new(0x99)]);

                args![this, Ptr::<()>::new(0x98)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_is_equal_matches() {
            Diff::new(entry!(
                0x00c3_8090,
                bsmultiboundaabb::bs_multi_bound_aabb_is_equal(
                    Ptr<BSMultiBoundAABB>,
                    Ptr<BSMultiBoundAABB>,
                ) -> bool
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let base = Rc::new(RefCell::new(true));
                let answer = base.clone();
                e.register_double(SHAPE_IS_EQUAL, move |_, _| ret(*answer.borrow() as u32));
                let a = aabb(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
                let b = aabb(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c3_8220,
                bsmultiboundaabb::bs_multi_bound_aabb_get_viewer_strings(
                    Ptr<BSMultiBoundAABB>,
                    Ptr,
                )
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                e.map(TYPE_NAME_WORD, 4);
                e.mem.set_u32(TYPE_NAME_WORD, 0xaaaa);
                e.register(SHAPE_GET_VIEWER_STRINGS, |_, _| ret(0));
                e.register(GET_VIEWER_STRING, |_, a| ret(a[0] + 1));
                e.register(POINT_GET_VIEWER_STRING, |_, a| ret(a[1]));
                let added = Rc::new(RefCell::new(vec![]));
                let log = added.clone();
                e.register_double(ADD_VIEWER_STRING, move |e, a| {
                    log.borrow_mut().push((a[0], e.mem.u32(a[1])));
                    ret(0)
                });
                let this = aabb(e, [0.0; 3], [0.0; 3]);

                args![this, Ptr::<()>::new(0x500)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_q_type_matches() {
            Diff::new(entry!(
                0x00c3_82a0,
                bsmultiboundaabb::bs_multi_bound_aabb_q_type(Ptr<BSMultiBoundAABB>) -> bool
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this = aabb(e, [0.0; 3], [0.0; 3]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_check_bound_matches() {
            Diff::new(entry!(
                0x00c3_82b0,
                bsmultiboundaabb::bs_multi_bound_aabb_check_bound(
                    Ptr<BSMultiBoundAABB>,
                    Ptr,
                ) -> u32
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this = aabb(e, [0.0; 3], [1.0, 1.0, 1.0]);
                let inside = sphere(e, [0.0, 0.0, 0.0, 0.5]);
                args![this, inside].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_check_bound_ov2_matches() {
            Diff::new(entry!(
                0x00c3_84f0,
                bsmultiboundaabb::bs_multi_bound_aabb_check_bound_ov2(
                    Ptr<BSMultiBoundAABB>,
                    Ptr,
                ) -> u32
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this = aabb(e, [0.0; 3], [1.0, 1.0, 1.0]);
                let (_shape, bound) = bound_of_kind(e, [0.5, 0.0, 0.0], [0.25, 0.25, 0.25], 1);
                args![this, bound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_get_ni_bound_matches() {
            Diff::new(entry!(
                0x00c3_89e0,
                bsmultiboundaabb::bs_multi_bound_aabb_get_ni_bound(Ptr<BSMultiBoundAABB>, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                e.register(POINT_LENGTH, |_, _a| Ret {
                    st0: 5.5,
                    ..Ret::default()
                });
                let this = aabb(e, [1.0, 2.0, 3.0], [3.0, 4.0, 0.0]);
                let out = e.mem.alloc(16);
                args![this, Ptr::<()>::new(out)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_q_point_within_matches() {
            Diff::new(entry!(
                0x00c3_8a20,
                bsmultiboundaabb::bs_multi_bound_aabb_q_point_within(
                    Ptr<BSMultiBoundAABB>,
                    Ptr,
                ) -> bool
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this = aabb(e, [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]);
                let point = |e: &mut Engine, x: f32, y: f32, z: f32| {
                    let at = e.mem.alloc(12);
                    e.mem.set_f32(at, x);
                    e.mem.set_f32(at + 4, y);
                    e.mem.set_f32(at + 8, z);
                    Ptr::<()>::new(at)
                };
                let inside = point(e, 1.5, 1.5, 1.5);
                args![this, inside].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_fast_point_within_matches() {
            Diff::new(entry!(
                0x00c3_9560,
                bsmultiboundaabb::bs_multi_bound_aabb_fast_point_within(
                    Ptr<BSMultiBoundAABB>,
                    f32,
                    f32,
                    f32,
                ) -> bool
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this = aabb(e, [0.0; 3], [1.0, 1.0, 1.0]);
                args![this, 0.5f32, -0.5f32, 1.005f32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_aabb_make_debug_geom_matches() {
            Diff::new(entry!(
                0x00c3_8b00,
                bsmultiboundaabb::bs_multi_bound_aabb_make_debug_geom(
                    Ptr<BSMultiBoundAABB>,
                    Ptr,
                    Ptr,
                    u32,
                    u32,
                    u32,
                    u32,
                )
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                engine(e);
                let this = aabb(e, [10.0, 20.0, 30.0], [1.0, 2.0, 3.0]);
                e.map(LINE_COLOR, 16);
                for word in 0..4 {
                    e.mem.set_u32(LINE_COLOR + 4 * word, 0xc0 + word);
                }
                let (lines, _line_positions, _line_colors, _line_flags) = geometry(e, 24);
                let (triangles, _triangle_positions, _triangle_colors, _) = geometry(e, 36);
                let list = e.mem.alloc(72);
                let _triangle_data = e.mem.u32(triangles.addr() + 0xb8);
                e.register_double(GET_TRI_LIST, move |_, _a| ret(list));
                args![this, lines, triangles, 1u32, 2u32, 3u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsmultiboundcapsule_cases {
    use super::*;
    use engine_typed::multibound::{bsmultiboundcapsule, MULTIBOUND};
    const LINK_OBJECT_TARGET_00C4FA10: u32 = 0x00c4_fa10;
    const POINT_A: u32 = 0x0c;
    const POINT_B: u32 = 0x18;
    const RADIUS: u32 = 0x24;
    const CAPSULE_SIZE: u32 = 0x28;
    const SHAPE_CONSTRUCT: u32 = 0x00c4_f980;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c4_f9b0;
    const SHAPE_LOAD_BINARY: u32 = 0x00c4_f9f0;
    const SHAPE_REGISTER_STREAMABLES: u32 = 0x00c4_fa30;
    const SHAPE_SAVE_BINARY: u32 = 0x00c4_fa60;
    const SHAPE_IS_EQUAL: u32 = 0x00c4_fa80;
    const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c4_fab0;
    const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const POINT_LOAD_BINARY: u32 = 0x00a5_9be0;
    const POINT_SAVE_BINARY: u32 = 0x00a6_9780;
    const STREAM_LOAD_FLOAT: u32 = 0x00a2_6df0;
    const STREAM_SAVE_FLOAT: u32 = 0x00a3_da50;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const TYPE_NAME_WORD: u32 = 0x0120_4398;
    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const FLOAT_VIEWER_STRING: u32 = 0x00a7_d550;
    const ADD_VIEWER_STRING: u32 = 0x0096_a610;
    mod tests {
        use super::*;

        #[test]
        fn fn_00526ac0_matches() {
            Diff::new(entry!(0x0052_6ac0,bsmultiboundcapsule::fn_00526ac0(Ptr) -> f64))
                .family(&MULTIBOUND)
                .setup(|e, _| {
                    let object = e.mem.alloc(0x28);
                    e.mem.set_f32(object + 0x20, 9.0);
                    for value in [1.5f32, -1.0, 0.0, f32::NEG_INFINITY] {
                        e.mem.set_f32(object + 0x24, value);
                    }
                    // A signaling single NaN comes back quiet, its payload widened.
                    e.mem.set_u32(object + 0x24, 0x7f80_0001);
                    args![object].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c60ec0_matches() {
            Diff::new(entry!(
                0x00c6_0ec0,
                bsmultiboundcapsule::fn_00c60ec0(Ptr, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                e.register(LINK_OBJECT_TARGET_00C4FA10, |_, _| Ret::default());

                args![0x1000u32, 0x2000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c61270_matches() {
            Diff::new(entry!(0x00c6_1270,bsmultiboundcapsule::fn_00c61270(Ptr) -> u32))
                .family(&MULTIBOUND)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod n067_tests {
        use super::*;
        fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }
        fn capsule(e: &mut Engine, a: [f32; 3], b: [f32; 3], radius: f32) -> u32 {
            let this = e.mem.alloc(CAPSULE_SIZE);
            for i in 0..3u32 {
                e.mem.set_f32(this + POINT_A + 4 * i, a[i as usize]);
                e.mem.set_f32(this + POINT_B + 4 * i, b[i as usize]);
            }
            e.mem.set_f32(this + RADIUS, radius);
            this
        }

        #[test]
        fn bs_multi_bound_capsule_create_clone_matches() {
            Diff::new(entry!(0x00c6_0d70,bsmultiboundcapsule::bs_multi_bound_capsule_create_clone(Ptr, Ptr) -> Ptr)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_CONSTRUCT, nothing);
        e.register(SHAPE_COPY_MEMBERS, nothing);
        e.register(NI_OBJECT_DESTRUCT, nothing);
        e.register(SIZED_DELETE, nothing);
        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());

        let this = capsule(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0);
        e.mem.set_u32(this + RADIUS, 0xff80_0001);
args![this, 0x66u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn fn_00c610a0_matches() {
            Diff::new(entry!(0x00c6_10a0,bsmultiboundcapsule::fn_00c610a0() -> Ptr))
                .family_with_doubles(&MULTIBOUND)
                .setup(|e, _| {
                    e.register(SHAPE_CONSTRUCT, nothing);
                    e.register(SHAPE_COPY_MEMBERS, nothing);
                    e.register(NI_OBJECT_DESTRUCT, nothing);
                    e.register(SIZED_DELETE, nothing);
                    e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());

                    let this = capsule(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0);
                    e.mem.set_u32(this + RADIUS, 0xff80_0001);
                    let _clone = e.call(0x00c6_0d70, &args![this, 0x66u32]).u32();

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00c6_1280,bsmultiboundcapsule::bs_multi_bound_capsule_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_CONSTRUCT, nothing);
        e.register(SHAPE_COPY_MEMBERS, nothing);
        e.register(NI_OBJECT_DESTRUCT, nothing);
        e.register(SIZED_DELETE, nothing);
        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());

        let this = capsule(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0);
        e.mem.set_u32(this + RADIUS, 0xff80_0001);
        let _clone = e.call(0x00c6_0d70, &args![this, 0x66u32]).u32();

        let _made = e.call(0x00c6_10a0, &args![]).u32();

        e.register(OPERATOR_NEW, |_, _| 0u32.into_ret());

args![this, 0u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_0e70,
                bsmultiboundcapsule::bs_multi_bound_capsule_load_binary(Ptr, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                for address in [
                    SHAPE_LOAD_BINARY,
                    POINT_LOAD_BINARY,
                    STREAM_LOAD_FLOAT,
                    SHAPE_SAVE_BINARY,
                    POINT_SAVE_BINARY,
                    STREAM_SAVE_FLOAT,
                ] {
                    e.register(address, nothing);
                }
                e.register(SHAPE_REGISTER_STREAMABLES, |_, a| (0x100 | a[1]).into_ret());

                args![0x100u32, 0x200u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_0f10,
                bsmultiboundcapsule::bs_multi_bound_capsule_save_binary(Ptr, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                for address in [
                    SHAPE_LOAD_BINARY,
                    POINT_LOAD_BINARY,
                    STREAM_LOAD_FLOAT,
                    SHAPE_SAVE_BINARY,
                    POINT_SAVE_BINARY,
                    STREAM_SAVE_FLOAT,
                ] {
                    e.register(address, nothing);
                }
                e.register(SHAPE_REGISTER_STREAMABLES, |_, a| (0x100 | a[1]).into_ret());

                e.call(0x00c6_0e70, &args![0x100u32, 0x200u32]);
                args![0x100u32, 0x200u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c60ee0_matches() {
            Diff::new(entry!(0x00c6_0ee0,bsmultiboundcapsule::fn_00c60ee0(Ptr, Ptr) -> bool))
                .family_with_doubles(&MULTIBOUND)
                .setup(|e, _| {
                    for address in [
                        SHAPE_LOAD_BINARY,
                        POINT_LOAD_BINARY,
                        STREAM_LOAD_FLOAT,
                        SHAPE_SAVE_BINARY,
                        POINT_SAVE_BINARY,
                        STREAM_SAVE_FLOAT,
                    ] {
                        e.register(address, nothing);
                    }
                    e.register(SHAPE_REGISTER_STREAMABLES, |_, a| (0x100 | a[1]).into_ret());

                    e.call(0x00c6_0e70, &args![0x100u32, 0x200u32]);
                    e.call(0x00c6_0f10, &args![0x100u32, 0x200u32]);

                    args![0x100u32, 1u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_is_equal_matches() {
            Diff::new(entry!(0x00c6_0f60,bsmultiboundcapsule::bs_multi_bound_capsule_is_equal(Ptr, Ptr) -> bool)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_IS_EQUAL, |_, _| 1u32.into_ret());
        let a = capsule(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0);
        let b = capsule(e, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0);
args![a, b].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c6_1120,
                bsmultiboundcapsule::bs_multi_bound_capsule_get_viewer_strings(Ptr, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
                e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
                e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(ADD_VIEWER_STRING, nothing);
                e.map(TYPE_NAME_WORD, 4);
                e.set_global(TYPE_NAME_WORD, 0x4321u32);
                let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

                args![this, 0x900u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_q_type_matches() {
            Diff::new(
                entry!(0x00c6_11d0,bsmultiboundcapsule::bs_multi_bound_capsule_q_type(Ptr) -> u32),
            )
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
                e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
                e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(ADD_VIEWER_STRING, nothing);
                e.map(TYPE_NAME_WORD, 4);
                e.set_global(TYPE_NAME_WORD, 0x4321u32);
                let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

                e.call(0x00c6_1120, &args![this, 0x900u32]);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_check_bound_matches() {
            Diff::new(entry!(0x00c6_11e0,bsmultiboundcapsule::bs_multi_bound_capsule_check_bound(Ptr, Ptr) -> u32)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
        e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(ADD_VIEWER_STRING, nothing);
        e.map(TYPE_NAME_WORD, 4);
        e.set_global(TYPE_NAME_WORD, 0x4321u32);
        let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

        e.call(0x00c6_1120, &args![this, 0x900u32]);

args![this, 0x10u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_within_frustum_matches() {
            Diff::new(entry!(0x00c6_1230,bsmultiboundcapsule::bs_multi_bound_capsule_within_frustum(Ptr, Ptr) -> bool)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
        e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(ADD_VIEWER_STRING, nothing);
        e.map(TYPE_NAME_WORD, 4);
        e.set_global(TYPE_NAME_WORD, 0x4321u32);
        let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

        e.call(0x00c6_1120, &args![this, 0x900u32]);

args![this, 0x10u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_completely_within_frustum_matches() {
            Diff::new(entry!(0x00c6_1240,bsmultiboundcapsule::bs_multi_bound_capsule_completely_within_frustum(Ptr, Ptr) -> bool)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
        e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(ADD_VIEWER_STRING, nothing);
        e.map(TYPE_NAME_WORD, 4);
        e.set_global(TYPE_NAME_WORD, 0x4321u32);
        let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

        e.call(0x00c6_1120, &args![this, 0x900u32]);

args![this, 0x10u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_get_ni_bound_matches() {
            Diff::new(entry!(
                0x00c6_1250,
                bsmultiboundcapsule::bs_multi_bound_capsule_get_ni_bound(Ptr, Ptr)
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
                e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
                e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(ADD_VIEWER_STRING, nothing);
                e.map(TYPE_NAME_WORD, 4);
                e.set_global(TYPE_NAME_WORD, 0x4321u32);
                let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

                e.call(0x00c6_1120, &args![this, 0x900u32]);

                args![this, 0x10u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_make_debug_geom_matches() {
            Diff::new(entry!(
                0x00c6_1260,
                bsmultiboundcapsule::bs_multi_bound_capsule_make_debug_geom(
                    Ptr, Ptr, Ptr, u32, u32, u32, u32
                )
            ))
            .family_with_doubles(&MULTIBOUND)
            .setup(|e, _| {
                e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
                e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
                e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
                e.register(ADD_VIEWER_STRING, nothing);
                e.map(TYPE_NAME_WORD, 4);
                e.set_global(TYPE_NAME_WORD, 0x4321u32);
                let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

                e.call(0x00c6_1120, &args![this, 0x900u32]);

                e.call(0x00c6_1250, &args![this, 0x10u32]);
                args![this, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_multi_bound_capsule_check_bound_ov2_matches() {
            Diff::new(entry!(0x00c6_11f0,bsmultiboundcapsule::bs_multi_bound_capsule_check_bound_ov2(Ptr, Ptr) -> u32)).family_with_doubles(&MULTIBOUND).setup(|e,_|{

        e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
        e.register(GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(POINT_GET_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(FLOAT_VIEWER_STRING, |_, a| a[1].into_ret());
        e.register(ADD_VIEWER_STRING, nothing);
        e.map(TYPE_NAME_WORD, 4);
        e.set_global(TYPE_NAME_WORD, 0x4321u32);
        let this = capsule(e, [0.0; 3], [0.0; 3], 1.5);

        e.call(0x00c6_1120, &args![this, 0x900u32]);

        e.call(0x00c6_1250, &args![this, 0x10u32]);
        e.call(
            0x00c6_1260,
            &args![this, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32],
        );
        // The other bound's type is asked for, then ignored.
        let vtable = e.mem.alloc(0x90);
        e.mem.set_u32(vtable + 0x8c, 0x0090_4000);
        e.register(0x0090_4000, |_, _| 1u32.into_ret());
        let shape = e.mem.alloc(4);
        e.mem.set_u32(shape, vtable);
        let other = e.mem.alloc(0x10);
        e.mem.set_u32(other + 0xc, shape);
args![this, other].to_vec()
}).run().assert_same();
        }
    }
}
mod edges {
    use super::*;
    use bsfurnituremarker::FurnitureMark;
    use bsmasterparticlesystem::BSMasterParticleSystem;
    use bsmultibound::BSMultiBound;
    use bsmultiboundaabb::BSMultiBoundAABB;
    use engine_core::typed::{diff::Input, leaf::LEAVES};
    use engine_typed::multibound::{
        bsmultibound, bsmultiboundaabb, bsmultiboundcapsule, MULTIBOUND,
    };
    use engine_typed::particles::{bsmasterparticlesystem, PARTICLES};
    use engine_typed::scene::{bsfurnituremarker, SCENE};

    fn marker(e: &mut Engine) -> (u32, u32) {
        let marker = e.mem.alloc(0x40);
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(16);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 12, 0x00ff_1300);
        e.register(0x00ff_1300, |_, _| 2u32.into_ret());
        for addr in [
            0x00a7_b300,
            0x00a7_b4a0,
            0x00a5_9be0,
            0x00a3_0370,
            0x00a6_43b0,
            0x00a5_b950,
            0x00aa_4060,
            0x00a6_9780,
            0x00a2_9550,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x00a2_6df0, |e, a| {
            e.mem.set_u32(a[1], 0);
            Ret::default()
        });
        for page in [0x0120_3000, 0x0101_2000, 0x0101_7000] {
            e.map(page, 4096);
        }
        e.mem.set_f32(0x0120_31cc, std::f32::consts::TAU);
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_u32(0x0120_31c0, 0x1234);
        (marker, stream)
    }
    fn master(e: &mut Engine) -> (u32, u32) {
        let system = e.mem.alloc(0xe0);
        let other = e.mem.alloc(0x280);
        e.mem.set_u16(system + 0xba, 5);
        e.map(0x0120_4000, 4096);
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00c5_da70, |_, a| a[0].into_ret());
        for addr in [
            0x00a5_dc80,
            0x00a5_e5b0,
            0x00a5_e880,
            0x00a5_e600,
            0x00a5_ea70,
            0x00a3_03a0,
            0x0044_adf0,
            0x00a7_d330,
            0x00a7_d510,
            0x00a7_d490,
            0x0096_a610,
        ] {
            e.register(addr, |_, _| 1u32.into_ret());
        }
        (system, other)
    }
    fn bounds(e: &mut Engine) -> (u32, u32) {
        e.map(0x011a_946c, 36);
        e.map(0x0101_2000, 4096);
        for i in 0..3 {
            e.mem.set_f32(0x011a_946c + 16 * i, 1.0);
        }
        let bound = e.mem.alloc(0x80);
        let other = e.mem.alloc(0x80);
        let shape = e.mem.alloc(8);
        let vt = e.mem.alloc(0x50);
        e.mem.set_u32(bound + 12, shape);
        e.mem.set_u32(shape, vt);
        e.mem.set_u32(vt + 0x48, 0x00ff_1320);
        for a in [
            0x00ff_1320,
            0x00a5_d450,
            0x0066_b0d0,
            0x00c4_f980,
            0x00c4_f9b0,
        ] {
            e.register(a, |_, _| Ret::default());
        }
        (bound, other)
    }
    #[test]
    fn bs_multi_bound_copy_members_direct() {
        Diff::new(entry!(
            0x00c3_5fe0,
            bsmultibound::bs_multi_bound_copy_members(Ptr<BSMultiBound>, Ptr<BSMultiBound>, u32)
        ))
        .family_with_doubles(&MULTIBOUND)
        .setup(|e, _| {
            let (a, b) = bounds(e);
            vec![a, b, 0x1234]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_multi_bound_capsule_bs_multi_bound_capsule_direct() {
        Diff::new(entry!(0x00c6_0d50,bsmultiboundcapsule::bs_multi_bound_capsule_bs_multi_bound_capsule(Ptr) -> Ptr)).family_with_doubles(&MULTIBOUND).setup(|e,_|{let (a,_)=bounds(e);vec![a]}).run().assert_same();
    }
    #[test]
    fn bs_multi_bound_capsule_copy_members_direct() {
        Diff::new(entry!(
            0x00c6_0e00,
            bsmultiboundcapsule::bs_multi_bound_capsule_copy_members(Ptr, Ptr, Ptr)
        ))
        .family_with_doubles(&MULTIBOUND)
        .setup(|e, _| {
            let (a, b) = bounds(e);
            vec![a, b, 0x1234]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_multi_bound_aabb_completely_within_frustum_direct() {
        Diff::new(entry!(
            0x00c3_8920,
            bsmultiboundaabb::bs_multi_bound_aabb_completely_within_frustum(
                Ptr<BSMultiBoundAABB>,
                Ptr,
            ) -> bool
        ))
        .family_with_doubles(&MULTIBOUND)
        .family_with_doubles(&LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (a, b) = bounds(e);
            e.mem.set_u32(b + 0x60, c.word(0));
            e.mem.set_f32(b, 1.0);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn furniture_mark_save_binary_direct() {
        Diff::new(entry!(
            0x00c5_4660,
            bsfurnituremarker::furniture_mark_save_binary(Ptr, Ptr)
        ))
        .family(&SCENE)
        .setup(|e, _| {
            let (a, b) = marker(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn furniture_mark_set_heading_direct() {
        Diff::new(entry!(
            0x00c5_4550,
            bsfurnituremarker::furniture_mark_set_heading(Ptr<FurnitureMark>, f32)
        ))
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 0x3f80_0000, 0xbf80_0000, 0x4110_0000])])
        .setup(|e, c| {
            let (a, _) = marker(e);
            vec![a, c.word(0)]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn furniture_mark_load_binary_direct() {
        Diff::new(entry!(
            0x00c5_45d0,
            bsfurnituremarker::furniture_mark_load_binary(Ptr<FurnitureMark>, Ptr)
        ))
        .family(&SCENE)
        .setup(|e, _| {
            let (a, b) = marker(e);
            e.mem.set_u16(a + 12, 0xffff);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn fn_00c543e0_direct() {
        Diff::new(entry!(0x00c5_43e0, bsfurnituremarker::fn_00c543e0(Ptr)))
            .family(&SCENE)
            .setup(|e, _| {
                let (a, _) = marker(e);
                vec![a]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn bs_furniture_marker_destructor_direct() {
        Diff::new(entry!(
            0x00c5_3fa0,
            bsfurnituremarker::bs_furniture_marker_destructor(Ptr)
        ))
        .family(&SCENE)
        .setup(|e, _| {
            let (a, _) = marker(e);
            vec![a]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_furniture_marker_load_binary_direct() {
        Diff::new(entry!(
            0x00c5_40a0,
            bsfurnituremarker::bs_furniture_marker_load_binary(Ptr, Ptr)
        ))
        .family(&SCENE)
        .setup(|e, _| {
            let (a, b) = marker(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_master_particle_system_create_clone_direct() {
        Diff::new(entry!(
            0x00c5_e4d0,
            bsmasterparticlesystem::bs_master_particle_system_create_clone(
                Ptr<BSMasterParticleSystem>,
                Ptr,
            ) -> Ptr
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            let (a, b) = master(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn fn_00c5e560_direct() {
        Diff::new(entry!(
            0x00c5_e560,
            bsmasterparticlesystem::fn_00c5e560(Ptr<BSMasterParticleSystem>, Ptr, Ptr)
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            let (a, b) = master(e);
            vec![a, b, 0x1234]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_master_particle_system_register_streamables_direct() {
        Diff::new(entry!(
            0x00c5_e720,
            bsmasterparticlesystem::bs_master_particle_system_register_streamables(
                Ptr<BSMasterParticleSystem>,
                Ptr,
            )
                -> bool
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            let (a, b) = master(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_master_particle_system_save_binary_direct() {
        Diff::new(entry!(
            0x00c5_e7a0,
            bsmasterparticlesystem::bs_master_particle_system_save_binary(
                Ptr<BSMasterParticleSystem>,
                Ptr,
            )
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            let (a, b) = master(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_master_particle_system_is_equal_direct() {
        Diff::new(entry!(
            0x00c5_e830,
            bsmasterparticlesystem::bs_master_particle_system_is_equal(
                Ptr<BSMasterParticleSystem>,
                Ptr<BSMasterParticleSystem>,
            ) -> bool
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            let (a, b) = master(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn bs_master_particle_system_get_viewer_strings_direct() {
        Diff::new(entry!(
            0x00c5_e9f0,
            bsmasterparticlesystem::bs_master_particle_system_get_viewer_strings(
                Ptr<BSMasterParticleSystem>,
                Ptr,
            )
        ))
        .family(&PARTICLES)
        .setup(|e, _| {
            let (a, b) = master(e);
            vec![a, b]
        })
        .run()
        .assert_same();
    }
}
