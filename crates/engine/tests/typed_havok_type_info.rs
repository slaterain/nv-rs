//! Havok type-info records. Give constructors a nonzero backing image so that
//! zeroing an array, skipping a field or changing a vtable is observable.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{
    type_info_103, type_info_104, type_info_105, type_info_106, type_info_107, type_info_108,
    type_info_109, type_info_110, type_info_111, type_info_112, HAVOK,
};

fn stand_in(_: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        eax: a[0].rotate_left(5) ^ 0x7123_0981,
        ..Ret::default()
    }
}

fn setup(e: &mut Engine, flag: u32, null: bool, arity: usize) -> Vec<u32> {
    let router = e.mem.alloc(32);
    let heap = e.mem.alloc(8);
    e.mem.set_u32(router + 0x10, heap);
    e.map(0x0126_8108, 4);
    e.register_double(0x00fd_f044, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.put_vtable(0x0300_0000, &[0x0300_0100, 0, 0x0300_0120, 0, 0x0300_0140]);
    e.mem.set_u32(heap, 0x0300_0000);
    for slot in [0x0300_0100, 0x0300_0120, 0x0300_0140] {
        e.register(slot, stand_in);
    }
    for addr in [
        0x00c9_05b0,
        0x00cb_0a70,
        0x00cb_0c00,
        0x00cc_e530,
        0x00cd_2c50,
        0x00cd_ea00,
        0x00ce_5360,
        0x00d2_1ce0,
        0x00d2_1de0,
        0x00d4_f270,
        0x00d5_1620,
        0x00dd_0420,
        0x00dd_c870,
        0x00df_b5a0,
        0x00df_d840,
        0x00df_f930,
        0x00df_fb00,
        0x00e0_bf30,
        0x00e0_f700,
        0x00e3_60f0,
        0x00e3_df50,
        0x00e3_f900,
        0x00e4_8a80,
        0x00e4_9f40,
    ] {
        e.register(addr, stand_in);
    }
    // A temporary constructed on the stack must return its first word, not
    // the constructor's return register or a zero-filled stack slot.
    for ctor in [
        0x00e4_ad00,
        0x00e4_ae80,
        0x00e4_af80,
        0x00cd_f760,
        0x00ce_25f0,
        0x00cf_56f0,
        0x00d5_0c00,
        0x00d5_3df0,
        0x00d5_7b20,
        0x00d5_9830,
        0x00dc_d380,
        0x00e3_b060,
        0x00e3_b960,
        0x00e3_dbd0,
        0x00e3_e380,
        0x00e3_f510,
        0x00e4_0ca0,
        0x00e4_5010,
        0x00e4_5120,
        0x00e4_6300,
        0x00e4_66a0,
        0x00e4_6f20,
    ] {
        e.register_double(ctor, move |e, a| {
            e.mem.set_u32(a[0], ctor.rotate_left(9));
            stand_in(e, a)
        });
    }
    let obj = e.mem.alloc(0x900) + 0x80;
    for i in (0..0x800).step_by(4) {
        e.mem.set_u32(
            obj + i,
            (0x100 + i) | if flag == 0 { 0 } else { 0x8000_0000 },
        );
    }
    e.mem.set_u32(obj, 0x0300_0000);
    e.mem.set_u32(obj + 4, 0x1020);
    e.mem.set_u8(obj + 0x9a, u8::from(flag == 1));
    e.mem.set_u8(obj + 0x116, u8::from(flag == 1));
    vec![if null { 0 } else { obj }, flag][..arity].to_vec()
}

#[test]
fn hkp_list_shape_child_info_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d1a0,
        type_info_105::hkp_list_shape_child_info_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_list_shape_cleanup() {
    Diff::new(entry!(
        0x00df_d1c0,
        type_info_105::hkp_list_shape_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_list_shape_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_d1e0,
        type_info_105::hkp_list_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_112_byte_object() {
    Diff::new(entry!(0x00df_d200, type_info_105::read_vtable_from_112_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_convex_vertices_shape_four_vectors_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d220,
        type_info_105::hkp_convex_vertices_shape_four_vectors_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_vertices_shape_cleanup() {
    Diff::new(entry!(
        0x00df_d240,
        type_info_105::hkp_convex_vertices_shape_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_vertices_shape_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_d260,
        type_info_105::hkp_convex_vertices_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_112_byte_object_ov2() {
    Diff::new(entry!(0x00df_d280, type_info_105::read_vtable_from_112_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_big_triangle_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d2b0,
        type_info_105::hkp_compressed_mesh_shape_big_triangle_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_cleanup() {
    Diff::new(entry!(
        0x00df_d2e0,
        type_info_105::hkp_compressed_mesh_shape_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_d300,
        type_info_105::hkp_compressed_mesh_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_240_byte_object() {
    Diff::new(entry!(0x00df_d320, type_info_105::read_vtable_from_240_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_chunk_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d340,
        type_info_105::hkp_compressed_mesh_shape_chunk_empty_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_convex_piece_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d350,
        type_info_105::hkp_compressed_mesh_shape_convex_piece_empty_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_chunk_cleanup() {
    Diff::new(entry!(
        0x00df_d360,
        type_info_105::hkp_compressed_mesh_shape_chunk_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_compressed_mesh_shape_convex_piece_cleanup() {
    Diff::new(entry!(
        0x00df_d370,
        type_info_105::hkp_compressed_mesh_shape_convex_piece_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn release_4_arrays() {
    Diff::new(entry!(0x00df_d380, type_info_105::release_4_arrays(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn release_3_arrays() {
    Diff::new(entry!(0x00df_d440, type_info_105::release_3_arrays(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn hkp_cd_body_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d4d0,
        type_info_105::hkp_cd_body_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_broad_phase_handle_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d4f0,
        type_info_105::hkp_broad_phase_handle_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_broad_phase_handle_empty_cleanup_ov2() {
    Diff::new(entry!(
        0x00df_d510,
        type_info_105::hkp_broad_phase_handle_empty_cleanup_ov2(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_agent1n_sector_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d520,
        type_info_105::hkp_agent1n_sector_empty_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_agent1n_sector_empty_cleanup_ov2() {
    Diff::new(entry!(
        0x00df_d530,
        type_info_105::hkp_agent1n_sector_empty_cleanup_ov2(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_description_element_decl_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d550,
        type_info_105::hkx_vertex_description_element_decl_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_description_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_d570,
        type_info_105::hkx_vertex_description_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_description_release_arrays() {
    Diff::new(entry!(
        0x00df_d5a0,
        type_info_105::hkx_vertex_description_release_arrays(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_buffer_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_d600,
        type_info_105::hkx_vertex_buffer_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_buffer_cleanup() {
    Diff::new(entry!(
        0x00df_d620,
        type_info_105::hkx_vertex_buffer_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_112_byte_object_ov3() {
    Diff::new(entry!(0x00df_d630, type_info_105::read_vtable_from_112_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkx_vertex_buffer_vertex_data_empty_cleanup() {
    Diff::new(entry!(
        0x00df_d660,
        type_info_105::hkx_vertex_buffer_vertex_data_empty_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_buffer_vertex_data_cleanup() {
    Diff::new(entry!(
        0x00df_d670,
        type_info_105::hkx_vertex_buffer_vertex_data_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn release_5_arrays() {
    Diff::new(entry!(0x00df_d680, type_info_105::release_5_arrays(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn hkx_node_annotation_data_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_d770,
        type_info_105::hkx_node_annotation_data_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkx_node_cleanup() {
    Diff::new(entry!(0x00df_d7a0, type_info_105::hkx_node_cleanup(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn hkx_node_annotation_data_cleanup() {
    Diff::new(entry!(
        0x00df_d7c0,
        type_info_105::hkx_node_annotation_data_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor() {
    Diff::new(entry!(
        0x00df_d7d0,
        type_info_105::finish_using_constructor(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_92_byte_object() {
    Diff::new(entry!(0x00df_d800, type_info_105::read_vtable_from_92_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov2() {
    Diff::new(entry!(
        0x00df_bbf0,
        type_info_106::finish_using_constructor_ov2(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn cleanup_loaded_object() {
    Diff::new(entry!(0x00df_bc20, type_info_106::cleanup_loaded_object(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov3() {
    Diff::new(entry!(
        0x00df_bc30,
        type_info_106::finish_using_constructor_ov3(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn cleanup_loaded_object_ov2() {
    Diff::new(entry!(0x00df_bc70, type_info_106::cleanup_loaded_object_ov2(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov4() {
    Diff::new(entry!(
        0x00df_bc80,
        type_info_106::finish_using_constructor_ov4(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn cleanup_loaded_object_ov3() {
    Diff::new(entry!(0x00df_bca0, type_info_106::cleanup_loaded_object_ov3(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn empty_cleanup() {
    Diff::new(entry!(0x00df_bcb0, type_info_106::empty_cleanup(u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word() {
    Diff::new(
        entry!(0x00df_bcd0, type_info_106::call_destructor_without_free_return_word(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields() {
    Diff::new(entry!(
        0x00df_bcf0,
        type_info_106::restore_vtable_and_fields(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable() {
    Diff::new(entry!(0x00df_bd30, type_info_106::static_vtable() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn destroy_and_free_if_owned() {
    Diff::new(entry!(0x00df_bd40, type_info_106::destroy_and_free_if_owned(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_8() {
    Diff::new(entry!(0x00df_bd70, type_info_106::delete_from_offset_8(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn empty_callback() {
    Diff::new(entry!(0x00df_bdb0, type_info_106::empty_callback()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov2() {
    Diff::new(entry!(0x00df_bdd0, type_info_106::call_destructor_without_free_return_word_ov2(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_and_fields() {
    Diff::new(entry!(
        0x00df_bdf0,
        type_info_106::finish_using_constructor_and_fields(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_224_byte_object() {
    Diff::new(entry!(0x00df_be20, type_info_106::read_vtable_from_224_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_vehicle_friction_description_axis_description_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_be80,
        type_info_106::hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_friction_description_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_bea0,
        type_info_106::hkp_vehicle_friction_description_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_friction_status_axis_status_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_bec0,
        type_info_106::hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_friction_status_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_bee0,
        type_info_106::hkp_vehicle_friction_status_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_friction_status_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_bf00,
        type_info_106::hkp_vehicle_friction_status_finish_loaded_object(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_bf10,
        type_info_106::hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(
            u32
        )
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_default_suspension_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_bf30,
        type_info_106::hkp_vehicle_default_suspension_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_default_suspension_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_bf50,
        type_info_106::hkp_vehicle_default_suspension_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov2() {
    Diff::new(entry!(0x00df_bf60, type_info_106::static_vtable_ov2() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov2() {
    Diff::new(entry!(0x00df_c020, type_info_106::empty_callback_ov2()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov3() {
    Diff::new(entry!(0x00df_c040, type_info_106::call_destructor_without_free_return_word_ov3(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable() {
    Diff::new(entry!(0x00df_c060, type_info_106::restore_vtable(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov3() {
    Diff::new(entry!(0x00df_c070, type_info_106::static_vtable_ov3() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov3() {
    Diff::new(entry!(0x00df_c0f0, type_info_106::empty_callback_ov3()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov4() {
    Diff::new(entry!(0x00df_c110, type_info_106::call_destructor_without_free_return_word_ov4(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov2() {
    Diff::new(entry!(0x00df_c130, type_info_106::restore_vtable_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov4() {
    Diff::new(entry!(0x00df_c140, type_info_106::static_vtable_ov4() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_tyremark_point_empty_cleanup() {
    Diff::new(entry!(
        0x00df_c210,
        type_info_106::hkp_tyremark_point_empty_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_tyremarks_wheel_cleanup() {
    Diff::new(entry!(
        0x00df_c230,
        type_info_106::hkp_tyremarks_wheel_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_tyremarks_info_cleanup() {
    Diff::new(entry!(
        0x00df_c250,
        type_info_106::hkp_tyremarks_info_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_tyremark_point_empty_cleanup_ov2() {
    Diff::new(entry!(
        0x00df_c270,
        type_info_106::hkp_tyremark_point_empty_cleanup_ov2(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_tyremarks_wheel_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_c280,
        type_info_106::hkp_tyremarks_wheel_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov5() {
    Diff::new(entry!(0x00df_c290, type_info_106::static_vtable_ov5() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_tyremarks_info_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_c2a0,
        type_info_106::hkp_tyremarks_info_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov6() {
    Diff::new(entry!(0x00df_c2b0, type_info_106::static_vtable_ov6() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov5() {
    Diff::new(entry!(0x00df_c380, type_info_106::call_destructor_without_free_return_word_ov5(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov4() {
    Diff::new(entry!(0x00df_c3a0, type_info_106::cleanup_loaded_object_ov4(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let args = setup(e, c.word(0), false, 1);
            for offset in [0, 12] {
                let array = args[0] + offset;
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array + 4, 0);
                e.mem.set_u32(array + 8, c.word(0) & 0x8000_0000);
            }
            args
        })
        .run()
        .assert_same();
}

#[test]
fn cleanup_loaded_object_ov5() {
    Diff::new(entry!(0x00df_c3b0, type_info_106::cleanup_loaded_object_ov5(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let args = setup(e, c.word(0), false, 1);
            for offset in [0, 12] {
                let array = args[0] + offset;
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array + 4, 0);
                e.mem.set_u32(array + 8, c.word(0) & 0x8000_0000);
            }
            args
        })
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov4() {
    Diff::new(entry!(
        0x00df_c3c0,
        type_info_106::empty_callback_ov4(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov5() {
    Diff::new(entry!(
        0x00df_c3d0,
        type_info_106::empty_callback_ov5(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov5() {
    Diff::new(entry!(
        0x00df_c3e0,
        type_info_106::finish_using_constructor_ov5(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_320_byte_object() {
    Diff::new(entry!(0x00df_c400, type_info_106::read_vtable_from_320_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn empty_cleanup_ov2() {
    Diff::new(entry!(0x00df_c430, type_info_106::empty_cleanup_ov2(u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov6() {
    Diff::new(entry!(0x00df_c450, type_info_106::call_destructor_without_free_return_word_ov6(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov3() {
    Diff::new(entry!(
        0x00df_c470,
        type_info_106::restore_vtable_ov3(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov7() {
    Diff::new(entry!(0x00df_c480, type_info_106::static_vtable_ov7() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_cleanup_ov3() {
    Diff::new(entry!(0x00df_c4c0, type_info_106::empty_cleanup_ov3(u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn empty_cleanup_ov4() {
    Diff::new(entry!(0x00df_c4e0, type_info_106::empty_cleanup_ov4(u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov7() {
    Diff::new(entry!(0x00df_c500, type_info_106::call_destructor_without_free_return_word_ov7(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov4() {
    Diff::new(entry!(
        0x00df_c520,
        type_info_106::restore_vtable_ov4(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov8() {
    Diff::new(entry!(0x00df_c530, type_info_106::static_vtable_ov8() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov8() {
    Diff::new(entry!(0x00df_d940, type_info_106::call_destructor_without_free_return_word_ov8(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn empty_callback_ov6() {
    Diff::new(entry!(
        0x00df_d960,
        type_info_106::empty_callback_ov6(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn clear_reference() {
    Diff::new(entry!(0x00df_d970, type_info_106::clear_reference(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov6() {
    Diff::new(entry!(
        0x00df_d990,
        type_info_106::finish_using_constructor_ov6(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_128_byte_object() {
    Diff::new(entry!(0x00df_d9b0, type_info_106::read_vtable_from_128_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov7() {
    Diff::new(entry!(
        0x00df_da10,
        type_info_106::finish_using_constructor_ov7(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov8() {
    Diff::new(entry!(
        0x00df_da50,
        type_info_106::finish_using_constructor_ov8(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov9() {
    Diff::new(entry!(0x00df_da70, type_info_106::call_destructor_without_free_return_word_ov9(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_32_byte_object() {
    Diff::new(entry!(0x00df_da80, type_info_106::read_vtable_from_32_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn cleanup_loaded_object_ov6() {
    Diff::new(entry!(0x00df_dab0, type_info_106::cleanup_loaded_object_ov6(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov9() {
    Diff::new(entry!(
        0x00df_dad0,
        type_info_106::finish_using_constructor_ov9(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov10() {
    Diff::new(entry!(0x00df_db00, type_info_106::call_destructor_without_free_return_word_ov10(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov11() {
    Diff::new(entry!(0x00df_db20, type_info_106::call_destructor_without_free_return_word_ov11(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov7() {
    Diff::new(entry!(0x00df_db40, type_info_106::cleanup_loaded_object_ov7(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 1))
        .run()
        .assert_same();
}

#[test]
fn cleanup_loaded_object_ov8() {
    Diff::new(entry!(
        0x00df_db50,
        type_info_106::cleanup_loaded_object_ov8(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov9() {
    Diff::new(entry!(0x00df_db60, type_info_106::static_vtable_ov9() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn cleanup_loaded_object_ov9() {
    Diff::new(entry!(
        0x00df_db70,
        type_info_106::cleanup_loaded_object_ov9(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov10() {
    Diff::new(entry!(0x00df_db80, type_info_106::static_vtable_ov10() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkx_attribute_group_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_dd30,
        type_info_106::hkx_attribute_group_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkx_attribute_group_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_dd50,
        type_info_106::hkx_attribute_group_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkx_attribute_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_dd60,
        type_info_106::hkx_attribute_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkx_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_dd90,
        type_info_106::hkx_attribute_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_packfile_section_header_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_ddb0,
        type_info_106::hk_packfile_section_header_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_packfile_header_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_ddd0,
        type_info_106::hk_packfile_header_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_trace_stream_title_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_ddf0,
        type_info_106::hk_trace_stream_title_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_trace_stream_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_de10,
        type_info_106::hk_trace_stream_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_trace_stream_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_de30,
        type_info_106::hk_trace_stream_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov11() {
    Diff::new(entry!(0x00df_de50, type_info_106::static_vtable_ov11() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_swept_transform_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_de60,
        type_info_106::hk_swept_transform_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_sphere_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_de80,
        type_info_106::hk_sphere_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_motion_state_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_dea0,
        type_info_106::hk_motion_state_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_string_map_string_map_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_dec0,
        type_info_106::hk_monitor_stream_string_map_string_map_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_string_map_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_def0,
        type_info_106::hk_monitor_stream_string_map_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_frame_info_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_df20,
        type_info_106::hk_monitor_stream_frame_info_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_color_table_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_df50,
        type_info_106::hk_monitor_stream_color_table_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_color_table_color_pair_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_df70,
        type_info_106::hk_monitor_stream_color_table_color_pair_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_string_map_string_map_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_df90,
        type_info_106::hk_monitor_stream_string_map_string_map_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_color_table_color_pair_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_dfa0,
        type_info_106::hk_monitor_stream_color_table_color_pair_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_color_table_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_dfb0,
        type_info_106::hk_monitor_stream_color_table_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov12() {
    Diff::new(entry!(0x00df_dfc0, type_info_106::static_vtable_ov12() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_monitor_stream_string_map_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_dfd0,
        type_info_106::hk_monitor_stream_string_map_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_serialized_display_marker_cleanup() {
    Diff::new(entry!(
        0x00df_f0b0,
        type_info_107::hkp_serialized_display_marker_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_serialized_display_marker_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f0d0,
        type_info_107::hkp_serialized_display_marker_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov13() {
    Diff::new(entry!(0x00df_f0e0, type_info_107::static_vtable_ov13() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov2() {
    Diff::new(entry!(
        0x00df_f0f0,
        type_info_107::finish_using_constructor_and_fields_ov2(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_reorient_action_cleanup() {
    Diff::new(entry!(
        0x00df_f120,
        type_info_107::hkp_reorient_action_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_80_byte_object() {
    Diff::new(entry!(0x00df_f130, type_info_107::read_vtable_from_80_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_projectile_gun_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f170,
        type_info_107::hkp_projectile_gun_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_projectile_gun_cleanup() {
    Diff::new(entry!(
        0x00df_f190,
        type_info_107::hkp_projectile_gun_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object() {
    Diff::new(entry!(0x00df_f1a0, type_info_107::read_vtable_from_64_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_physics_system_with_contacts_cleanup() {
    Diff::new(entry!(
        0x00df_f1d0,
        type_info_107::hkp_physics_system_with_contacts_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov3() {
    Diff::new(entry!(
        0x00df_f1f0,
        type_info_107::finish_using_constructor_and_fields_ov3(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_80_byte_object_ov2() {
    Diff::new(entry!(0x00df_f220, type_info_107::read_vtable_from_80_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_mouse_spring_action_cleanup() {
    Diff::new(entry!(
        0x00df_f250,
        type_info_107::hkp_mouse_spring_action_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov4() {
    Diff::new(entry!(
        0x00df_f270,
        type_info_107::finish_using_constructor_and_fields_ov4(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_96_byte_object() {
    Diff::new(entry!(0x00df_f2b0, type_info_107::read_vtable_from_96_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_mounted_ball_gun_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f2e0,
        type_info_107::hkp_mounted_ball_gun_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_mounted_ball_gun_cleanup() {
    Diff::new(entry!(
        0x00df_f300,
        type_info_107::hkp_mounted_ball_gun_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_112_byte_object_ov4() {
    Diff::new(entry!(0x00df_f310, type_info_107::read_vtable_from_112_byte_object_ov4() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov5() {
    Diff::new(entry!(
        0x00df_f340,
        type_info_107::finish_using_constructor_and_fields_ov5(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_motor_action_cleanup() {
    Diff::new(entry!(
        0x00df_f370,
        type_info_107::hkp_motor_action_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov2() {
    Diff::new(entry!(0x00df_f380, type_info_107::read_vtable_from_64_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_group_collision_filter_cleanup() {
    Diff::new(entry!(
        0x00df_f3c0,
        type_info_107::hkp_group_collision_filter_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_group_collision_filter_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f3e0,
        type_info_107::hkp_group_collision_filter_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov14() {
    Diff::new(entry!(0x00df_f430, type_info_107::static_vtable_ov14() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_8_ov2() {
    Diff::new(entry!(0x00df_f440, type_info_107::delete_from_offset_8_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_12() {
    Diff::new(entry!(0x00df_f450, type_info_107::delete_from_offset_12(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_20() {
    Diff::new(entry!(0x00df_f460, type_info_107::delete_from_offset_20(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn destroy_and_free_if_owned_ov2() {
    Diff::new(entry!(0x00df_f470, type_info_107::destroy_and_free_if_owned_ov2(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn hkp_gravity_gun_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f4c0,
        type_info_107::hkp_gravity_gun_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_gravity_gun_cleanup() {
    Diff::new(entry!(
        0x00df_f4e0,
        type_info_107::hkp_gravity_gun_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov2() {
    Diff::new(entry!(0x00df_f4f0, type_info_107::read_vtable_from_96_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_first_person_gun_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f520,
        type_info_107::hkp_first_person_gun_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hkp_first_person_gun_cleanup() {
    Diff::new(entry!(
        0x00df_f540,
        type_info_107::hkp_first_person_gun_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov2() {
    Diff::new(entry!(0x00df_f550, type_info_107::read_vtable_from_32_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_display_binding_data_rigid_body_cleanup() {
    Diff::new(entry!(
        0x00df_f580,
        type_info_107::hkp_display_binding_data_rigid_body_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_display_binding_data_physics_system_cleanup() {
    Diff::new(entry!(
        0x00df_f5a0,
        type_info_107::hkp_display_binding_data_physics_system_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_display_binding_data_cleanup() {
    Diff::new(entry!(
        0x00df_f5c0,
        type_info_107::hkp_display_binding_data_cleanup(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_display_binding_data_rigid_body_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f5e0,
        type_info_107::hkp_display_binding_data_rigid_body_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov15() {
    Diff::new(entry!(0x00df_f5f0, type_info_107::static_vtable_ov15() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_display_binding_data_physics_system_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f600,
        type_info_107::hkp_display_binding_data_physics_system_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov16() {
    Diff::new(entry!(0x00df_f610, type_info_107::static_vtable_ov16() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_display_binding_data_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_f620,
        type_info_107::hkp_display_binding_data_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov17() {
    Diff::new(entry!(0x00df_f630, type_info_107::static_vtable_ov17() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_geometry_triangle_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e080,
        type_info_108::hk_geometry_triangle_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_geometry_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_e0b0,
        type_info_108::hk_geometry_finish_loaded_object(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hk_geometry_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e0c0,
        type_info_108::hk_geometry_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_custom_attributes_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e0d0,
        type_info_108::hk_custom_attributes_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_custom_attributes_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e0f0,
        type_info_108::hk_custom_attributes_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_contact_point_material_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e110,
        type_info_108::hk_contact_point_material_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_contact_point_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e130,
        type_info_108::hk_contact_point_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_color_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e150,
        type_info_108::hk_color_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_class_member_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e170,
        type_info_108::hk_class_member_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_class_enum_item_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e190,
        type_info_108::hk_class_enum_item_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_class_enum_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e1b0,
        type_info_108::hk_class_enum_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_class_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e1d0,
        type_info_108::hk_class_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hk_bit_field_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_e200,
        type_info_108::hk_bit_field_finish_loaded_object(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 2))
    .run()
    .assert_same();
}

#[test]
fn hk_bit_field_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e210,
        type_info_108::hk_bit_field_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hka_ragdoll_instance_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_e250,
        type_info_108::hka_ragdoll_instance_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn hka_ragdoll_instance_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e270,
        type_info_108::hka_ragdoll_instance_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object() {
    Diff::new(entry!(0x00df_e280, type_info_108::read_vtable_from_48_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hka_skeleton_mapper_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e2b0,
        type_info_108::hka_skeleton_mapper_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hka_skeleton_mapper_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_e2d0,
        type_info_108::hka_skeleton_mapper_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_128_byte_object_ov2() {
    Diff::new(entry!(0x00df_e2f0, type_info_108::read_vtable_from_128_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hka_interleaved_uncompressed_animation_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_e320,
        type_info_108::hka_interleaved_uncompressed_animation_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hka_interleaved_uncompressed_animation_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_e340,
        type_info_108::hka_interleaved_uncompressed_animation_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov18() {
    Diff::new(entry!(0x00df_e350, type_info_108::static_vtable_ov18() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov10() {
    Diff::new(entry!(
        0x00df_e410,
        type_info_108::finish_using_constructor_ov10(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov12() {
    Diff::new(entry!(0x00df_e430, type_info_108::call_destructor_without_free_return_word_ov12(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_160_byte_object() {
    Diff::new(entry!(0x00df_e440, type_info_108::read_vtable_from_160_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov13() {
    Diff::new(entry!(0x00df_e470, type_info_108::call_destructor_without_free_return_word_ov13(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov5() {
    Diff::new(entry!(
        0x00df_e490,
        type_info_108::restore_vtable_ov5(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov19() {
    Diff::new(entry!(0x00df_e4a0, type_info_108::static_vtable_ov19() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov14() {
    Diff::new(entry!(0x00df_e4e0, type_info_108::call_destructor_without_free_return_word_ov14(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov6() {
    Diff::new(entry!(
        0x00df_e500,
        type_info_108::restore_vtable_ov6(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov20() {
    Diff::new(entry!(0x00df_e510, type_info_108::static_vtable_ov20() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov15() {
    Diff::new(entry!(0x00df_e590, type_info_108::call_destructor_without_free_return_word_ov15(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov11() {
    Diff::new(entry!(
        0x00df_e5b0,
        type_info_108::finish_using_constructor_ov11(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_108_byte_object() {
    Diff::new(entry!(0x00df_e5e0, type_info_108::read_vtable_from_108_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov16() {
    Diff::new(entry!(0x00df_e670, type_info_108::call_destructor_without_free_return_word_ov16(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov7() {
    Diff::new(entry!(
        0x00df_e690,
        type_info_108::restore_vtable_ov7(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov21() {
    Diff::new(entry!(0x00df_e6a0, type_info_108::static_vtable_ov21() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov17() {
    Diff::new(entry!(0x00df_e6e0, type_info_108::call_destructor_without_free_return_word_ov17(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov8() {
    Diff::new(entry!(0x00df_e700, type_info_108::restore_vtable_ov8(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov22() {
    Diff::new(entry!(0x00df_e710, type_info_108::static_vtable_ov22() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov18() {
    Diff::new(entry!(0x00df_e970, type_info_108::call_destructor_without_free_return_word_ov18(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov12() {
    Diff::new(entry!(
        0x00df_e990,
        type_info_108::finish_using_constructor_ov12(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov2() {
    Diff::new(entry!(0x00df_e9b0, type_info_108::read_vtable_from_48_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov19() {
    Diff::new(entry!(0x00df_eaa0, type_info_108::call_destructor_without_free_return_word_ov19(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov2() {
    Diff::new(entry!(0x00df_eac0, type_info_108::restore_vtable_and_fields_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov23() {
    Diff::new(entry!(0x00df_eb00, type_info_108::static_vtable_ov23() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov20() {
    Diff::new(entry!(0x00df_eb40, type_info_108::call_destructor_without_free_return_word_ov20(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov9() {
    Diff::new(entry!(0x00df_eb60, type_info_108::restore_vtable_ov9(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov24() {
    Diff::new(entry!(0x00df_eb70, type_info_108::static_vtable_ov24() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov21() {
    Diff::new(entry!(0x00df_ebb0, type_info_108::call_destructor_without_free_return_word_ov21(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov10() {
    Diff::new(entry!(
        0x00df_ebd0,
        type_info_108::cleanup_loaded_object_ov10(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov25() {
    Diff::new(entry!(0x00df_ebe0, type_info_108::static_vtable_ov25() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov22() {
    Diff::new(entry!(0x00df_ebf0, type_info_108::call_destructor_without_free_return_word_ov22(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov11() {
    Diff::new(entry!(
        0x00df_ec10,
        type_info_108::cleanup_loaded_object_ov11(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov26() {
    Diff::new(entry!(0x00df_ec20, type_info_108::static_vtable_ov26() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov23() {
    Diff::new(entry!(0x00df_ec30, type_info_108::call_destructor_without_free_return_word_ov23(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov24() {
    Diff::new(entry!(0x00df_ec50, type_info_108::call_destructor_without_free_return_word_ov24(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov12() {
    Diff::new(entry!(
        0x00df_ec70,
        type_info_108::cleanup_loaded_object_ov12(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov27() {
    Diff::new(entry!(0x00df_ec80, type_info_108::static_vtable_ov27() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn cleanup_loaded_object_ov13() {
    Diff::new(entry!(
        0x00df_ec90,
        type_info_108::cleanup_loaded_object_ov13(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov28() {
    Diff::new(entry!(0x00df_eca0, type_info_108::static_vtable_ov28() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov25() {
    Diff::new(entry!(0x00df_ecb0, type_info_108::call_destructor_without_free_return_word_ov25(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov14() {
    Diff::new(entry!(
        0x00df_ecd0,
        type_info_108::cleanup_loaded_object_ov14(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov29() {
    Diff::new(entry!(0x00df_ece0, type_info_108::static_vtable_ov29() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov26() {
    Diff::new(entry!(0x00df_ecf0, type_info_108::call_destructor_without_free_return_word_ov26(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov15() {
    Diff::new(entry!(
        0x00df_ed10,
        type_info_108::cleanup_loaded_object_ov15(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov30() {
    Diff::new(entry!(0x00df_ed20, type_info_108::static_vtable_ov30() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov27() {
    Diff::new(entry!(0x00df_ede0, type_info_108::call_destructor_without_free_return_word_ov27(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov10() {
    Diff::new(entry!(0x00df_ee00, type_info_108::restore_vtable_ov10(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov31() {
    Diff::new(entry!(0x00df_ee10, type_info_108::static_vtable_ov31() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov28() {
    Diff::new(entry!(0x00df_ee80, type_info_108::call_destructor_without_free_return_word_ov28(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov11() {
    Diff::new(entry!(
        0x00df_eea0,
        type_info_108::restore_vtable_ov11(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov32() {
    Diff::new(entry!(0x00df_eeb0, type_info_108::static_vtable_ov32() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov29() {
    Diff::new(entry!(0x00df_eec0, type_info_108::call_destructor_without_free_return_word_ov29(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov12() {
    Diff::new(entry!(
        0x00df_eee0,
        type_info_108::restore_vtable_ov12(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov33() {
    Diff::new(entry!(0x00df_eef0, type_info_108::static_vtable_ov33() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov30() {
    Diff::new(entry!(0x00df_ef00, type_info_108::call_destructor_without_free_return_word_ov30(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov3() {
    Diff::new(entry!(
        0x00df_ef20,
        type_info_108::restore_vtable_and_fields_ov3(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov34() {
    Diff::new(entry!(0x00df_ef40, type_info_108::static_vtable_ov34() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov6() {
    Diff::new(entry!(
        0x00df_ef50,
        type_info_108::finish_using_constructor_and_fields_ov6(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov31() {
    Diff::new(entry!(0x00df_ef80, type_info_108::call_destructor_without_free_return_word_ov31(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov3() {
    Diff::new(entry!(0x00df_ef90, type_info_108::read_vtable_from_96_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov32() {
    Diff::new(entry!(0x00df_efd0, type_info_108::call_destructor_without_free_return_word_ov32(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov13() {
    Diff::new(entry!(
        0x00df_eff0,
        type_info_108::restore_vtable_ov13(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov35() {
    Diff::new(entry!(0x00df_f000, type_info_108::static_vtable_ov35() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov33() {
    Diff::new(entry!(0x00df_f870, type_info_108::call_destructor_without_free_return_word_ov33(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov13() {
    Diff::new(entry!(
        0x00df_f890,
        type_info_108::finish_using_constructor_ov13(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov3() {
    Diff::new(entry!(0x00df_f8b0, type_info_108::read_vtable_from_64_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables() {
    Diff::new(entry!(0x00df_f8d0, type_info_108::construct_with_vtables(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_48() {
    Diff::new(entry!(0x00df_f990, type_info_108::delete_from_offset_48(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_20_ov2() {
    Diff::new(entry!(0x00df_f9a0, type_info_108::delete_from_offset_20_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov7() {
    Diff::new(entry!(
        0x00df_f9b0,
        type_info_108::finish_using_constructor_and_fields_ov7(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov34() {
    Diff::new(entry!(0x00df_f9e0, type_info_108::call_destructor_without_free_return_word_ov34(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov4() {
    Diff::new(entry!(0x00df_f9f0, type_info_108::read_vtable_from_96_byte_object_ov4() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov35() {
    Diff::new(entry!(0x00df_fa30, type_info_108::call_destructor_without_free_return_word_ov35(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov14() {
    Diff::new(entry!(
        0x00df_fa50,
        type_info_108::finish_using_constructor_ov14(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov4() {
    Diff::new(entry!(0x00df_fa70, type_info_108::read_vtable_from_64_byte_object_ov4() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov2() {
    Diff::new(entry!(0x00df_fa90, type_info_108::construct_with_vtables_ov2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov36() {
    Diff::new(entry!(0x00df_faf0, type_info_108::static_vtable_ov36() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free() {
    Diff::new(entry!(
        0x00e0_00a0,
        type_info_109::call_destructor_without_free(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov15() {
    Diff::new(entry!(
        0x00e0_00c0,
        type_info_109::finish_using_constructor_ov15(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov5() {
    Diff::new(entry!(0x00e0_00e0, type_info_109::read_vtable_from_96_byte_object_ov5() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov2() {
    Diff::new(entry!(
        0x00e0_0100,
        type_info_109::call_destructor_without_free_ov2(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov4() {
    Diff::new(entry!(
        0x00e0_0120,
        type_info_109::restore_vtable_and_fields_ov4(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov37() {
    Diff::new(entry!(0x00e0_0150, type_info_109::static_vtable_ov37() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov3() {
    Diff::new(entry!(
        0x00e0_0160,
        type_info_109::call_destructor_without_free_ov3(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_ov14() {
    Diff::new(entry!(
        0x00e0_0180,
        type_info_109::restore_vtable_ov14(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov38() {
    Diff::new(entry!(0x00e0_0190, type_info_109::static_vtable_ov38() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov4() {
    Diff::new(entry!(
        0x00e0_01a0,
        type_info_109::call_destructor_without_free_ov4(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov8() {
    Diff::new(entry!(
        0x00e0_01c0,
        type_info_109::finish_using_constructor_and_fields_ov8(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov3() {
    Diff::new(entry!(0x00e0_01f0, type_info_109::read_vtable_from_32_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov5() {
    Diff::new(entry!(
        0x00e0_0220,
        type_info_109::call_destructor_without_free_ov5(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov9() {
    Diff::new(entry!(
        0x00e0_0240,
        type_info_109::finish_using_constructor_and_fields_ov9(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_80_byte_object_ov3() {
    Diff::new(entry!(0x00e0_0290, type_info_109::read_vtable_from_80_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov6() {
    Diff::new(entry!(
        0x00e0_02d0,
        type_info_109::call_destructor_without_free_ov6(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov5() {
    Diff::new(entry!(
        0x00e0_02f0,
        type_info_109::restore_vtable_and_fields_ov5(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov39() {
    Diff::new(entry!(0x00e0_0320, type_info_109::static_vtable_ov39() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov7() {
    Diff::new(entry!(
        0x00e0_0330,
        type_info_109::call_destructor_without_free_ov7(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_ov15() {
    Diff::new(entry!(
        0x00e0_0350,
        type_info_109::restore_vtable_ov15(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov40() {
    Diff::new(entry!(0x00e0_0360, type_info_109::static_vtable_ov40() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov8() {
    Diff::new(entry!(
        0x00e0_0370,
        type_info_109::call_destructor_without_free_ov8(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov16() {
    Diff::new(entry!(
        0x00e0_0390,
        type_info_109::finish_using_constructor_ov16(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_368_byte_object() {
    Diff::new(entry!(0x00e0_03b0, type_info_109::read_vtable_from_368_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_arrays() {
    Diff::new(entry!(0x00e0_03d0, type_info_109::construct_with_arrays(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov9() {
    Diff::new(entry!(
        0x00e0_0430,
        type_info_109::call_destructor_without_free_ov9(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov6() {
    Diff::new(entry!(
        0x00e0_0450,
        type_info_109::restore_vtable_and_fields_ov6(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov41() {
    Diff::new(entry!(0x00e0_0480, type_info_109::static_vtable_ov41() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov10() {
    Diff::new(entry!(
        0x00e0_0490,
        type_info_109::call_destructor_without_free_ov10(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov17() {
    Diff::new(entry!(
        0x00e0_04b0,
        type_info_109::finish_using_constructor_ov17(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_224_byte_object_ov2() {
    Diff::new(entry!(0x00e0_04d0, type_info_109::read_vtable_from_224_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_arrays_ov2() {
    Diff::new(entry!(0x00e0_04f0, type_info_109::construct_with_arrays_ov2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov11() {
    Diff::new(entry!(
        0x00e0_0550,
        type_info_109::call_destructor_without_free_ov11(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov7() {
    Diff::new(entry!(
        0x00e0_0570,
        type_info_109::restore_vtable_and_fields_ov7(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov42() {
    Diff::new(entry!(0x00e0_05a0, type_info_109::static_vtable_ov42() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov12() {
    Diff::new(entry!(
        0x00e0_05b0,
        type_info_109::call_destructor_without_free_ov12(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov18() {
    Diff::new(entry!(
        0x00e0_05d0,
        type_info_109::finish_using_constructor_ov18(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov5() {
    Diff::new(entry!(0x00e0_05f0, type_info_109::read_vtable_from_64_byte_object_ov5() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov3() {
    Diff::new(entry!(0x00e0_0610, type_info_109::construct_with_vtables_ov3(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov13() {
    Diff::new(entry!(
        0x00e0_0670,
        type_info_109::call_destructor_without_free_ov13(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov19() {
    Diff::new(entry!(
        0x00e0_0690,
        type_info_109::finish_using_constructor_ov19(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov3() {
    Diff::new(entry!(0x00e0_06b0, type_info_109::read_vtable_from_48_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov4() {
    Diff::new(entry!(0x00e0_06d0, type_info_109::construct_with_vtables_ov4(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov14() {
    Diff::new(entry!(
        0x00e0_0720,
        type_info_109::call_destructor_without_free_ov14(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov8() {
    Diff::new(entry!(
        0x00e0_0740,
        type_info_109::restore_vtable_and_fields_ov8(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov43() {
    Diff::new(entry!(0x00e0_0780, type_info_109::static_vtable_ov43() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov15() {
    Diff::new(entry!(
        0x00e0_0790,
        type_info_109::call_destructor_without_free_ov15(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov9() {
    Diff::new(entry!(
        0x00e0_07b0,
        type_info_109::restore_vtable_and_fields_ov9(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov44() {
    Diff::new(entry!(0x00e0_07e0, type_info_109::static_vtable_ov44() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov16() {
    Diff::new(entry!(
        0x00e0_07f0,
        type_info_109::call_destructor_without_free_ov16(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_ov16() {
    Diff::new(entry!(
        0x00e0_0810,
        type_info_109::restore_vtable_ov16(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov45() {
    Diff::new(entry!(0x00e0_0820, type_info_109::static_vtable_ov45() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_remove_terminals_mopp_modifier_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0930,
        type_info_110::hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_remove_terminals_mopp_modifier_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0950,
        type_info_110::hkp_remove_terminals_mopp_modifier_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov46() {
    Diff::new(entry!(0x00e0_0970, type_info_110::static_vtable_ov46() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_plane_shape_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_09c0,
        type_info_110::hkp_plane_shape_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_plane_shape_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_09e0,
        type_info_110::hkp_plane_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov47() {
    Diff::new(entry!(0x00e0_0a10, type_info_110::static_vtable_ov47() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_null_collision_filter_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0a20,
        type_info_110::hkp_null_collision_filter_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_null_collision_filter_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0a40,
        type_info_110::hkp_null_collision_filter_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov4() {
    Diff::new(entry!(0x00e0_0a60, type_info_110::read_vtable_from_48_byte_object_ov4() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov5() {
    Diff::new(entry!(0x00e0_0a80, type_info_110::construct_with_vtables_ov5(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn hkp_multi_sphere_shape_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0ae0,
        type_info_110::hkp_multi_sphere_shape_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_multi_sphere_shape_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0b00,
        type_info_110::hkp_multi_sphere_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov48() {
    Diff::new(entry!(0x00e0_0b30, type_info_110::static_vtable_ov48() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_group_filter_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0b40,
        type_info_110::hkp_group_filter_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_group_filter_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0b60,
        type_info_110::hkp_group_filter_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_256_byte_object() {
    Diff::new(entry!(0x00e0_0b80, type_info_110::read_vtable_from_256_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov6() {
    Diff::new(entry!(0x00e0_0ba0, type_info_110::construct_with_vtables_ov6(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_16() {
    Diff::new(entry!(0x00e0_0c00, type_info_110::delete_from_offset_16(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_20_ov3() {
    Diff::new(entry!(0x00e0_0c10, type_info_110::delete_from_offset_20_ov3(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_8_ov3() {
    Diff::new(entry!(0x00e0_0c20, type_info_110::delete_from_offset_8_ov3(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_12_ov2() {
    Diff::new(entry!(0x00e0_0c30, type_info_110::delete_from_offset_12_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn destroy_and_free_if_owned_ov3() {
    Diff::new(entry!(0x00e0_0c40, type_info_110::destroy_and_free_if_owned_ov3(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn hkp_fast_mesh_shape_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0c70,
        type_info_110::hkp_fast_mesh_shape_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov10() {
    Diff::new(entry!(
        0x00e0_0c90,
        type_info_110::finish_using_constructor_and_fields_ov10(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov6() {
    Diff::new(entry!(0x00e0_0cd0, type_info_110::read_vtable_from_96_byte_object_ov6() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_default_convex_list_filter_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0cf0,
        type_info_110::hkp_default_convex_list_filter_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_default_convex_list_filter_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0d10,
        type_info_110::hkp_default_convex_list_filter_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov49() {
    Diff::new(entry!(0x00e0_0d20, type_info_110::static_vtable_ov49() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_cylinder_shape_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0d30,
        type_info_110::hkp_cylinder_shape_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_cylinder_shape_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0d50,
        type_info_110::hkp_cylinder_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov7() {
    Diff::new(entry!(0x00e0_0d70, type_info_110::read_vtable_from_96_byte_object_ov7() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_convex_vertices_connectivity_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00e0_0d90,
        type_info_110::hkp_convex_vertices_connectivity_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_vertices_connectivity_finish_loaded_object() {
    Diff::new(entry!(
        0x00e0_0db0,
        type_info_110::hkp_convex_vertices_connectivity_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov50() {
    Diff::new(entry!(0x00e0_0dc0, type_info_110::static_vtable_ov50() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_48_ov2() {
    Diff::new(entry!(0x00df_fb60, type_info_111::delete_from_offset_48_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_20_ov4() {
    Diff::new(entry!(0x00df_fb70, type_info_111::delete_from_offset_20_ov4(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov20() {
    Diff::new(entry!(
        0x00df_fb80,
        type_info_111::finish_using_constructor_ov20(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov36() {
    Diff::new(entry!(0x00df_fba0, type_info_111::call_destructor_without_free_return_word_ov36(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_96_byte_object_ov8() {
    Diff::new(entry!(0x00df_fbb0, type_info_111::read_vtable_from_96_byte_object_ov8() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_and_fields_ov11() {
    Diff::new(entry!(
        0x00df_fbe0,
        type_info_111::finish_using_constructor_and_fields_ov11(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov37() {
    Diff::new(entry!(0x00df_fc10, type_info_111::call_destructor_without_free_return_word_ov37(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov6() {
    Diff::new(entry!(0x00df_fc20, type_info_111::read_vtable_from_64_byte_object_ov6() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov38() {
    Diff::new(entry!(0x00df_fc60, type_info_111::call_destructor_without_free_return_word_ov38(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov17() {
    Diff::new(entry!(
        0x00df_fc80,
        type_info_111::restore_vtable_ov17(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov51() {
    Diff::new(entry!(0x00df_fc90, type_info_111::static_vtable_ov51() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_velocity_constraint_motor_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_fd80,
        type_info_111::hkp_velocity_constraint_motor_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_velocity_constraint_motor_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_fda0,
        type_info_111::hkp_velocity_constraint_motor_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov52() {
    Diff::new(entry!(0x00df_fdb0, type_info_111::static_vtable_ov52() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_thin_box_motion_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_fdc0,
        type_info_111::hkp_thin_box_motion_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_thin_box_motion_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_fde0,
        type_info_111::hkp_thin_box_motion_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov53() {
    Diff::new(entry!(0x00df_fe10, type_info_111::static_vtable_ov53() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_spring_damper_constraint_motor_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_fe20,
        type_info_111::hkp_spring_damper_constraint_motor_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_spring_damper_constraint_motor_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_fe40,
        type_info_111::hkp_spring_damper_constraint_motor_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov54() {
    Diff::new(entry!(0x00df_fe50, type_info_111::static_vtable_ov54() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_sphere_motion_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_fe60,
        type_info_111::hkp_sphere_motion_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_motion_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_fe80,
        type_info_111::hkp_sphere_motion_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov55() {
    Diff::new(entry!(0x00df_feb0, type_info_111::static_vtable_ov55() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_position_constraint_motor_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_fec0,
        type_info_111::hkp_position_constraint_motor_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_position_constraint_motor_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_fee0,
        type_info_111::hkp_position_constraint_motor_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov56() {
    Diff::new(entry!(0x00df_fef0, type_info_111::static_vtable_ov56() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_point_to_path_constraint_data_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_ff00,
        type_info_111::hkp_point_to_path_constraint_data_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_point_to_path_constraint_data_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_ff20,
        type_info_111::hkp_point_to_path_constraint_data_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov57() {
    Diff::new(entry!(0x00df_ff50, type_info_111::static_vtable_ov57() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_malleable_constraint_data_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_ff60,
        type_info_111::hkp_malleable_constraint_data_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_malleable_constraint_data_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_ff80,
        type_info_111::hkp_malleable_constraint_data_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov4() {
    Diff::new(entry!(0x00df_ffa0, type_info_111::read_vtable_from_32_byte_object_ov4() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn hkp_linear_parametric_curve_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_ffc0,
        type_info_111::hkp_linear_parametric_curve_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_linear_parametric_curve_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_ffe0,
        type_info_111::hkp_linear_parametric_curve_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov58() {
    Diff::new(entry!(0x00df_fff0, type_info_111::static_vtable_ov58() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov39() {
    Diff::new(entry!(0x00e0_0e70, type_info_111::call_destructor_without_free_return_word_ov39(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov10() {
    Diff::new(entry!(
        0x00e0_0e90,
        type_info_111::restore_vtable_and_fields_ov10(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov59() {
    Diff::new(entry!(0x00e0_0ed0, type_info_111::static_vtable_ov59() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov40() {
    Diff::new(entry!(0x00e0_0ee0, type_info_111::call_destructor_without_free_return_word_ov40(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov11() {
    Diff::new(entry!(
        0x00e0_0f00,
        type_info_111::restore_vtable_and_fields_ov11(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov60() {
    Diff::new(entry!(0x00e0_0f40, type_info_111::static_vtable_ov60() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov41() {
    Diff::new(entry!(0x00e0_0f50, type_info_111::call_destructor_without_free_return_word_ov41(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov21() {
    Diff::new(entry!(
        0x00e0_0f70,
        type_info_111::finish_using_constructor_ov21(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov5() {
    Diff::new(entry!(0x00e0_0f90, type_info_111::read_vtable_from_48_byte_object_ov5() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov7() {
    Diff::new(entry!(0x00e0_0fb0, type_info_111::construct_with_vtables_ov7(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov42() {
    Diff::new(entry!(0x00e0_1050, type_info_111::call_destructor_without_free_return_word_ov42(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov12() {
    Diff::new(entry!(
        0x00e0_1070,
        type_info_111::restore_vtable_and_fields_ov12(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov61() {
    Diff::new(entry!(0x00e0_10b0, type_info_111::static_vtable_ov61() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov43() {
    Diff::new(entry!(0x00e0_10c0, type_info_111::call_destructor_without_free_return_word_ov43(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov13() {
    Diff::new(entry!(
        0x00e0_10e0,
        type_info_111::restore_vtable_and_fields_ov13(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov62() {
    Diff::new(entry!(0x00e0_1130, type_info_111::static_vtable_ov62() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov17() {
    Diff::new(entry!(
        0x00e0_11f0,
        type_info_111::call_destructor_without_free_ov17(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov22() {
    Diff::new(entry!(
        0x00e0_1210,
        type_info_111::finish_using_constructor_ov22(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov7() {
    Diff::new(entry!(0x00e0_1230, type_info_111::read_vtable_from_64_byte_object_ov7() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov8() {
    Diff::new(entry!(0x00e0_1250, type_info_111::construct_with_vtables_ov8(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_8_ov4() {
    Diff::new(entry!(0x00e0_12b0, type_info_111::delete_from_offset_8_ov4(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_12_ov3() {
    Diff::new(entry!(0x00e0_12c0, type_info_111::delete_from_offset_12_ov3(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_16_ov2() {
    Diff::new(entry!(0x00e0_12d0, type_info_111::delete_from_offset_16_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_20_ov5() {
    Diff::new(entry!(0x00e0_12e0, type_info_111::delete_from_offset_20_ov5(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn destroy_and_free_if_owned_ov4() {
    Diff::new(entry!(0x00e0_12f0, type_info_111::destroy_and_free_if_owned_ov4(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov18() {
    Diff::new(entry!(
        0x00e0_1320,
        type_info_111::call_destructor_without_free_ov18(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov14() {
    Diff::new(entry!(
        0x00e0_1340,
        type_info_111::restore_vtable_and_fields_ov14(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov63() {
    Diff::new(entry!(0x00e0_1370, type_info_111::static_vtable_ov63() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov19() {
    Diff::new(entry!(
        0x00e0_1380,
        type_info_111::call_destructor_without_free_ov19(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov15() {
    Diff::new(entry!(
        0x00e0_13a0,
        type_info_111::restore_vtable_and_fields_ov15(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov64() {
    Diff::new(entry!(0x00e0_13e0, type_info_111::static_vtable_ov64() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov20() {
    Diff::new(entry!(
        0x00e0_13f0,
        type_info_111::call_destructor_without_free_ov20(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov16() {
    Diff::new(entry!(
        0x00e0_1410,
        type_info_111::restore_vtable_and_fields_ov16(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov65() {
    Diff::new(entry!(0x00e0_1440, type_info_111::static_vtable_ov65() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov21() {
    Diff::new(entry!(
        0x00e0_1450,
        type_info_111::call_destructor_without_free_ov21(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov23() {
    Diff::new(entry!(
        0x00e0_1470,
        type_info_111::finish_using_constructor_ov23(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov6() {
    Diff::new(entry!(0x00e0_1490, type_info_111::read_vtable_from_48_byte_object_ov6() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov44() {
    Diff::new(entry!(0x00e0_1510, type_info_111::call_destructor_without_free_return_word_ov44(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov16() {
    Diff::new(entry!(
        0x00e0_1530,
        type_info_111::cleanup_loaded_object_ov16(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov66() {
    Diff::new(entry!(0x00e0_1540, type_info_111::static_vtable_ov66() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov45() {
    Diff::new(entry!(0x00e0_1550, type_info_111::call_destructor_without_free_return_word_ov45(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov17() {
    Diff::new(entry!(
        0x00e0_1570,
        type_info_111::cleanup_loaded_object_ov17(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov67() {
    Diff::new(entry!(0x00e0_1580, type_info_111::static_vtable_ov67() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov46() {
    Diff::new(entry!(0x00e0_1590, type_info_111::call_destructor_without_free_return_word_ov46(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov18() {
    Diff::new(entry!(
        0x00e0_15b0,
        type_info_111::cleanup_loaded_object_ov18(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov68() {
    Diff::new(entry!(0x00e0_15c0, type_info_111::static_vtable_ov68() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn destroy_and_free_if_owned_ov5() {
    Diff::new(entry!(0x00e0_15d0, type_info_111::destroy_and_free_if_owned_ov5(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov47() {
    Diff::new(entry!(0x00e0_1640, type_info_111::call_destructor_without_free_return_word_ov47(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov19() {
    Diff::new(entry!(
        0x00e0_1660,
        type_info_111::cleanup_loaded_object_ov19(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov69() {
    Diff::new(entry!(0x00e0_1670, type_info_111::static_vtable_ov69() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov48() {
    Diff::new(entry!(0x00e0_1680, type_info_111::call_destructor_without_free_return_word_ov48(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov20() {
    Diff::new(entry!(
        0x00e0_16a0,
        type_info_111::cleanup_loaded_object_ov20(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov70() {
    Diff::new(entry!(0x00e0_16b0, type_info_111::static_vtable_ov70() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov49() {
    Diff::new(entry!(0x00e0_16c0, type_info_111::call_destructor_without_free_return_word_ov49(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov24() {
    Diff::new(entry!(
        0x00e0_16e0,
        type_info_111::finish_using_constructor_ov24(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_44_byte_object() {
    Diff::new(entry!(0x00e0_1710, type_info_111::read_vtable_from_44_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov50() {
    Diff::new(entry!(0x00e0_17d0, type_info_111::call_destructor_without_free_return_word_ov50(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov25() {
    Diff::new(entry!(
        0x00e0_17f0,
        type_info_111::finish_using_constructor_ov25(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_44_byte_object_ov2() {
    Diff::new(entry!(0x00e0_1830, type_info_111::read_vtable_from_44_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov51() {
    Diff::new(entry!(0x00e0_18c0, type_info_111::call_destructor_without_free_return_word_ov51(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov18() {
    Diff::new(entry!(0x00e0_18e0, type_info_111::restore_vtable_ov18(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov71() {
    Diff::new(entry!(0x00e0_18f0, type_info_111::static_vtable_ov71() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov7() {
    Diff::new(entry!(0x00df_c570, type_info_103::empty_callback_ov7()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov8() {
    Diff::new(entry!(0x00df_c580, type_info_103::empty_callback_ov8()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov9() {
    Diff::new(entry!(0x00df_c5a0, type_info_103::empty_callback_ov9()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov10() {
    Diff::new(entry!(0x00df_c5c0, type_info_103::empty_callback_ov10()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov11() {
    Diff::new(entry!(0x00df_c5e0, type_info_103::empty_callback_ov11()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov22() {
    Diff::new(entry!(
        0x00df_c600,
        type_info_103::call_destructor_without_free_ov22(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_ov19() {
    Diff::new(entry!(
        0x00df_c620,
        type_info_103::restore_vtable_ov19(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov72() {
    Diff::new(entry!(0x00df_c630, type_info_103::static_vtable_ov72() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov12() {
    Diff::new(entry!(0x00df_c640, type_info_103::empty_callback_ov12()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov13() {
    Diff::new(entry!(0x00df_c650, type_info_103::empty_callback_ov13()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov14() {
    Diff::new(entry!(0x00df_c670, type_info_103::empty_callback_ov14()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov23() {
    Diff::new(entry!(
        0x00df_c690,
        type_info_103::call_destructor_without_free_ov23(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov15() {
    Diff::new(entry!(0x00df_c6b0, type_info_103::empty_callback_ov15()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov20() {
    Diff::new(entry!(
        0x00df_c6c0,
        type_info_103::restore_vtable_ov20(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov73() {
    Diff::new(entry!(0x00df_c6d0, type_info_103::static_vtable_ov73() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov16() {
    Diff::new(entry!(0x00df_c6e0, type_info_103::empty_callback_ov16()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov24() {
    Diff::new(entry!(
        0x00df_c700,
        type_info_103::call_destructor_without_free_ov24(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov17() {
    Diff::new(entry!(0x00df_c720, type_info_103::empty_callback_ov17()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov21() {
    Diff::new(entry!(
        0x00df_c730,
        type_info_103::restore_vtable_ov21(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov74() {
    Diff::new(entry!(0x00df_c740, type_info_103::static_vtable_ov74() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov18() {
    Diff::new(entry!(0x00df_c750, type_info_103::empty_callback_ov18()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov26() {
    Diff::new(entry!(
        0x00df_c770,
        type_info_103::finish_using_constructor_ov26(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_ov25() {
    Diff::new(entry!(
        0x00df_c790,
        type_info_103::call_destructor_without_free_ov25(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov7() {
    Diff::new(entry!(0x00df_c7a0, type_info_103::read_vtable_from_48_byte_object_ov7() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov19() {
    Diff::new(entry!(0x00df_c7d0, type_info_103::empty_callback_ov19()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov26() {
    Diff::new(entry!(
        0x00df_c7f0,
        type_info_103::call_destructor_without_free_ov26(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov27() {
    Diff::new(entry!(
        0x00df_c810,
        type_info_103::finish_using_constructor_ov27(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_368_byte_object_ov2() {
    Diff::new(entry!(0x00df_c830, type_info_103::read_vtable_from_368_byte_object_ov2() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_arrays_ov3() {
    Diff::new(entry!(0x00df_c850, type_info_103::construct_with_arrays_ov3(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov20() {
    Diff::new(entry!(0x00df_c8b0, type_info_103::empty_callback_ov20()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov27() {
    Diff::new(entry!(
        0x00df_c8d0,
        type_info_103::call_destructor_without_free_ov27(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov21() {
    Diff::new(entry!(0x00df_c8f0, type_info_103::empty_callback_ov21()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov22() {
    Diff::new(entry!(
        0x00df_c900,
        type_info_103::restore_vtable_ov22(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov75() {
    Diff::new(entry!(0x00df_c910, type_info_103::static_vtable_ov75() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov22() {
    Diff::new(entry!(0x00df_c920, type_info_103::empty_callback_ov22()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov28() {
    Diff::new(entry!(
        0x00df_c940,
        type_info_103::call_destructor_without_free_ov28(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov23() {
    Diff::new(entry!(0x00df_c960, type_info_103::empty_callback_ov23()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov28() {
    Diff::new(entry!(
        0x00df_c970,
        type_info_103::finish_using_constructor_ov28(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov76() {
    Diff::new(entry!(0x00df_c9a0, type_info_103::static_vtable_ov76() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov24() {
    Diff::new(entry!(0x00df_c9b0, type_info_103::empty_callback_ov24()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov29() {
    Diff::new(entry!(
        0x00df_c9d0,
        type_info_103::call_destructor_without_free_ov29(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov25() {
    Diff::new(entry!(0x00df_c9f0, type_info_103::empty_callback_ov25()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov29() {
    Diff::new(entry!(
        0x00df_ca00,
        type_info_103::finish_using_constructor_ov29(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov77() {
    Diff::new(entry!(0x00df_ca30, type_info_103::static_vtable_ov77() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov26() {
    Diff::new(entry!(0x00df_ca40, type_info_103::empty_callback_ov26()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov30() {
    Diff::new(entry!(
        0x00df_ca60,
        type_info_103::call_destructor_without_free_ov30(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov27() {
    Diff::new(entry!(0x00df_ca80, type_info_103::empty_callback_ov27()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov23() {
    Diff::new(entry!(
        0x00df_ca90,
        type_info_103::restore_vtable_ov23(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov78() {
    Diff::new(entry!(0x00df_caa0, type_info_103::static_vtable_ov78() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov28() {
    Diff::new(entry!(0x00df_cab0, type_info_103::empty_callback_ov28()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov31() {
    Diff::new(entry!(
        0x00df_cad0,
        type_info_103::call_destructor_without_free_ov31(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov29() {
    Diff::new(entry!(0x00df_caf0, type_info_103::empty_callback_ov29()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov24() {
    Diff::new(entry!(
        0x00df_cb00,
        type_info_104::restore_vtable_ov24(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov79() {
    Diff::new(entry!(0x00df_cb10, type_info_104::static_vtable_ov79() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov30() {
    Diff::new(entry!(0x00df_cb20, type_info_104::empty_callback_ov30()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov30() {
    Diff::new(entry!(
        0x00df_cb40,
        type_info_104::finish_using_constructor_ov30(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_ov32() {
    Diff::new(entry!(
        0x00df_cb60,
        type_info_104::call_destructor_without_free_ov32(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov8() {
    Diff::new(entry!(0x00df_cb70, type_info_104::read_vtable_from_64_byte_object_ov8() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov31() {
    Diff::new(entry!(0x00df_cba0, type_info_104::empty_callback_ov31()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov33() {
    Diff::new(entry!(
        0x00df_cbc0,
        type_info_104::call_destructor_without_free_ov33(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov32() {
    Diff::new(entry!(0x00df_cbe0, type_info_104::empty_callback_ov32()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov25() {
    Diff::new(entry!(
        0x00df_cbf0,
        type_info_104::restore_vtable_ov25(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov80() {
    Diff::new(entry!(0x00df_cc00, type_info_104::static_vtable_ov80() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov33() {
    Diff::new(entry!(0x00df_cc10, type_info_104::empty_callback_ov33()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov34() {
    Diff::new(entry!(
        0x00df_cc30,
        type_info_104::call_destructor_without_free_ov34(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov34() {
    Diff::new(entry!(0x00df_cc50, type_info_104::empty_callback_ov34()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov26() {
    Diff::new(entry!(
        0x00df_cc60,
        type_info_104::restore_vtable_ov26(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov81() {
    Diff::new(entry!(0x00df_cc70, type_info_104::static_vtable_ov81() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov35() {
    Diff::new(entry!(0x00df_cc80, type_info_104::empty_callback_ov35()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov35() {
    Diff::new(entry!(
        0x00df_cca0,
        type_info_104::call_destructor_without_free_ov35(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov36() {
    Diff::new(entry!(0x00df_ccc0, type_info_104::empty_callback_ov36()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov27() {
    Diff::new(entry!(
        0x00df_ccd0,
        type_info_104::restore_vtable_ov27(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov82() {
    Diff::new(entry!(0x00df_cce0, type_info_104::static_vtable_ov82() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov37() {
    Diff::new(entry!(0x00df_ccf0, type_info_104::empty_callback_ov37()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov36() {
    Diff::new(entry!(
        0x00df_cd10,
        type_info_104::call_destructor_without_free_ov36(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov38() {
    Diff::new(entry!(0x00df_cd30, type_info_104::empty_callback_ov38()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov28() {
    Diff::new(entry!(
        0x00df_cd40,
        type_info_104::restore_vtable_ov28(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov83() {
    Diff::new(entry!(0x00df_cd50, type_info_104::static_vtable_ov83() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov39() {
    Diff::new(entry!(0x00df_cd60, type_info_104::empty_callback_ov39()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov31() {
    Diff::new(entry!(
        0x00df_cd80,
        type_info_104::finish_using_constructor_ov31(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn cleanup_loaded_object_ov21() {
    Diff::new(entry!(
        0x00df_cdb0,
        type_info_104::cleanup_loaded_object_ov21(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov40() {
    Diff::new(entry!(0x00df_cdc0, type_info_104::empty_callback_ov40()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov32() {
    Diff::new(entry!(
        0x00df_cde0,
        type_info_104::finish_using_constructor_ov32(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_ov37() {
    Diff::new(entry!(
        0x00df_ce00,
        type_info_104::call_destructor_without_free_ov37(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_64_byte_object_ov9() {
    Diff::new(entry!(0x00df_ce10, type_info_104::read_vtable_from_64_byte_object_ov9() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov41() {
    Diff::new(entry!(0x00df_ce40, type_info_104::empty_callback_ov41()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov38() {
    Diff::new(entry!(
        0x00df_ce60,
        type_info_104::call_destructor_without_free_ov38(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn empty_callback_ov42() {
    Diff::new(entry!(0x00df_ce80, type_info_104::empty_callback_ov42()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_ov29() {
    Diff::new(entry!(
        0x00df_ce90,
        type_info_104::restore_vtable_ov29(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov84() {
    Diff::new(entry!(0x00df_cea0, type_info_104::static_vtable_ov84() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov43() {
    Diff::new(entry!(0x00df_ceb0, type_info_104::empty_callback_ov43()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov44() {
    Diff::new(entry!(0x00df_ced0, type_info_104::empty_callback_ov44()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov45() {
    Diff::new(entry!(0x00df_cee0, type_info_104::empty_callback_ov45()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov39() {
    Diff::new(entry!(
        0x00df_cf00,
        type_info_104::call_destructor_without_free_ov39(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn finish_using_constructor_ov33() {
    Diff::new(entry!(
        0x00df_cf20,
        type_info_104::finish_using_constructor_ov33(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_80_byte_object_ov4() {
    Diff::new(entry!(0x00df_cf40, type_info_104::read_vtable_from_80_byte_object_ov4() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn construct_with_vtables_ov9() {
    Diff::new(entry!(0x00df_cf60, type_info_104::construct_with_vtables_ov9(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn delete_from_offset_16_ov3() {
    Diff::new(entry!(0x00df_cfc0, type_info_104::delete_from_offset_16_ov3(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn release_3_arrays_ov2() {
    Diff::new(entry!(
        0x00df_cfd0,
        type_info_104::release_3_arrays_ov2(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn destroy_and_free_if_owned_ov6() {
    Diff::new(entry!(0x00df_d080, type_info_104::destroy_and_free_if_owned_ov6(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| setup(e, c.word(0), false, 2))
        .run()
        .assert_same();
}

#[test]
fn empty_callback_ov46() {
    Diff::new(entry!(0x00df_d0b0, type_info_104::empty_callback_ov46()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_ov40() {
    Diff::new(entry!(
        0x00df_d0d0,
        type_info_104::call_destructor_without_free_ov40(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| setup(e, c.word(0), false, 1))
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov17() {
    Diff::new(entry!(
        0x00df_d0f0,
        type_info_104::restore_vtable_and_fields_ov17(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov85() {
    Diff::new(entry!(0x00df_d120, type_info_104::static_vtable_ov85() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov52() {
    Diff::new(entry!(0x00e0_19d0, type_info_112::call_destructor_without_free_return_word_ov52(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov30() {
    Diff::new(entry!(
        0x00e0_19f0,
        type_info_112::restore_vtable_ov30(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov86() {
    Diff::new(entry!(0x00e0_1a00, type_info_112::static_vtable_ov86() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov53() {
    Diff::new(entry!(0x00e0_1a10, type_info_112::call_destructor_without_free_return_word_ov53(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov31() {
    Diff::new(entry!(
        0x00e0_1a30,
        type_info_112::restore_vtable_ov31(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov87() {
    Diff::new(entry!(0x00e0_1a40, type_info_112::static_vtable_ov87() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov54() {
    Diff::new(entry!(0x00e0_1af0, type_info_112::call_destructor_without_free_return_word_ov54(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov32() {
    Diff::new(entry!(0x00e0_1b10, type_info_112::restore_vtable_ov32(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov88() {
    Diff::new(entry!(0x00e0_1b20, type_info_112::static_vtable_ov88() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov55() {
    Diff::new(entry!(0x00e0_1c10, type_info_112::call_destructor_without_free_return_word_ov55(u32) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov34() {
    Diff::new(entry!(
        0x00e0_1c30,
        type_info_112::finish_using_constructor_ov34(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_188_byte_object() {
    Diff::new(entry!(0x00e0_1c60, type_info_112::read_vtable_from_188_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov56() {
    Diff::new(entry!(0x00e0_1cd0, type_info_112::call_destructor_without_free_return_word_ov56(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov35() {
    Diff::new(entry!(
        0x00e0_1cf0,
        type_info_112::finish_using_constructor_ov35(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_48_byte_object_ov8() {
    Diff::new(entry!(0x00e0_1d10, type_info_112::read_vtable_from_48_byte_object_ov8() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov57() {
    Diff::new(entry!(0x00e0_1e00, type_info_112::call_destructor_without_free_return_word_ov57(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov36() {
    Diff::new(entry!(
        0x00e0_1e20,
        type_info_112::finish_using_constructor_ov36(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov58() {
    Diff::new(entry!(0x00e0_1e40, type_info_112::call_destructor_without_free_return_word_ov58(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov5() {
    Diff::new(entry!(0x00e0_1e50, type_info_112::read_vtable_from_32_byte_object_ov5() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov37() {
    Diff::new(entry!(
        0x00e0_1e80,
        type_info_112::finish_using_constructor_ov37(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_44_byte_object_ov3() {
    Diff::new(entry!(0x00e0_1eb0, type_info_112::read_vtable_from_44_byte_object_ov3() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov59() {
    Diff::new(entry!(0x00e0_1f30, type_info_112::call_destructor_without_free_return_word_ov59(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov33() {
    Diff::new(entry!(0x00e0_1f50, type_info_112::restore_vtable_ov33(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov89() {
    Diff::new(entry!(0x00e0_1f60, type_info_112::static_vtable_ov89() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov38() {
    Diff::new(entry!(
        0x00e0_20c0,
        type_info_112::finish_using_constructor_ov38(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov60() {
    Diff::new(entry!(0x00e0_20e0, type_info_112::call_destructor_without_free_return_word_ov60(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov6() {
    Diff::new(entry!(0x00e0_20f0, type_info_112::read_vtable_from_32_byte_object_ov6() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov61() {
    Diff::new(entry!(0x00e0_2120, type_info_112::call_destructor_without_free_return_word_ov61(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov39() {
    Diff::new(entry!(
        0x00e0_2140,
        type_info_112::finish_using_constructor_ov39(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_60_byte_object() {
    Diff::new(entry!(0x00e0_2180, type_info_112::read_vtable_from_60_byte_object() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov62() {
    Diff::new(entry!(0x00e0_2260, type_info_112::call_destructor_without_free_return_word_ov62(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn finish_using_constructor_ov40() {
    Diff::new(entry!(
        0x00e0_2280,
        type_info_112::finish_using_constructor_ov40(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov7() {
    Diff::new(entry!(0x00e0_22a0, type_info_112::read_vtable_from_32_byte_object_ov7() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov63() {
    Diff::new(entry!(0x00e0_2340, type_info_112::call_destructor_without_free_return_word_ov63(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov34() {
    Diff::new(entry!(0x00e0_2360, type_info_112::restore_vtable_ov34(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov90() {
    Diff::new(entry!(0x00e0_2370, type_info_112::static_vtable_ov90() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov64() {
    Diff::new(entry!(0x00e0_2380, type_info_112::call_destructor_without_free_return_word_ov64(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov35() {
    Diff::new(entry!(0x00e0_23a0, type_info_112::restore_vtable_ov35(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov91() {
    Diff::new(entry!(0x00e0_23b0, type_info_112::static_vtable_ov91() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov65() {
    Diff::new(entry!(0x00e0_2460, type_info_112::call_destructor_without_free_return_word_ov65(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov22() {
    Diff::new(entry!(
        0x00e0_2480,
        type_info_112::cleanup_loaded_object_ov22(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov92() {
    Diff::new(entry!(0x00e0_2490, type_info_112::static_vtable_ov92() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov66() {
    Diff::new(entry!(0x00e0_24a0, type_info_112::call_destructor_without_free_return_word_ov66(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov23() {
    Diff::new(entry!(
        0x00e0_24c0,
        type_info_112::cleanup_loaded_object_ov23(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov93() {
    Diff::new(entry!(0x00e0_24d0, type_info_112::static_vtable_ov93() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov67() {
    Diff::new(entry!(0x00e0_24e0, type_info_112::call_destructor_without_free_return_word_ov67(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov24() {
    Diff::new(entry!(
        0x00e0_2500,
        type_info_112::cleanup_loaded_object_ov24(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov94() {
    Diff::new(entry!(0x00e0_2510, type_info_112::static_vtable_ov94() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov68() {
    Diff::new(entry!(0x00e0_2520, type_info_112::call_destructor_without_free_return_word_ov68(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov25() {
    Diff::new(entry!(
        0x00e0_2540,
        type_info_112::cleanup_loaded_object_ov25(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov95() {
    Diff::new(entry!(0x00e0_2550, type_info_112::static_vtable_ov95() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov69() {
    Diff::new(entry!(0x00e0_2560, type_info_112::call_destructor_without_free_return_word_ov69(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn cleanup_loaded_object_ov26() {
    Diff::new(entry!(
        0x00e0_2580,
        type_info_112::cleanup_loaded_object_ov26(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 1))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov96() {
    Diff::new(entry!(0x00e0_2590, type_info_112::static_vtable_ov96() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov70() {
    Diff::new(entry!(0x00e0_2610, type_info_112::call_destructor_without_free_return_word_ov70(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov36() {
    Diff::new(entry!(0x00e0_2630, type_info_112::restore_vtable_ov36(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
        .run()
        .assert_same();
}

#[test]
fn static_vtable_ov97() {
    Diff::new(entry!(0x00e0_2640, type_info_112::static_vtable_ov97() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov71() {
    Diff::new(entry!(0x00e0_26c0, type_info_112::call_destructor_without_free_return_word_ov71(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_ov37() {
    Diff::new(entry!(
        0x00e0_26e0,
        type_info_112::restore_vtable_ov37(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov98() {
    Diff::new(entry!(0x00e0_26f0, type_info_112::static_vtable_ov98() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn finish_using_constructor_ov41() {
    Diff::new(entry!(
        0x00e0_2700,
        type_info_112::finish_using_constructor_ov41(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov72() {
    Diff::new(entry!(0x00e0_2720, type_info_112::call_destructor_without_free_return_word_ov72(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn read_vtable_from_32_byte_object_ov8() {
    Diff::new(entry!(0x00e0_2730, type_info_112::read_vtable_from_32_byte_object_ov8() -> u32))
        .family(&HAVOK)
        .setup(|e, _| setup(e, 0, false, 0))
        .run()
        .assert_same();
}

#[test]
fn call_destructor_without_free_return_word_ov73() {
    Diff::new(entry!(0x00e0_2760, type_info_112::call_destructor_without_free_return_word_ov73(Ptr) -> u32)).family(&HAVOK).inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|setup(e,c.word(0),false,1)).run().assert_same();
}

#[test]
fn restore_vtable_and_fields_ov18() {
    Diff::new(entry!(
        0x00e0_2780,
        type_info_112::restore_vtable_and_fields_ov18(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, c| setup(e, c.word(0), c.word(1) != 0, 2))
    .run()
    .assert_same();
}

#[test]
fn static_vtable_ov99() {
    Diff::new(entry!(0x00e0_27a0, type_info_112::static_vtable_ov99() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}
