//! Exercise field operations with zero, nonzero and boundary values.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{scalar, HAVOK};
fn record(e: &mut Engine, word: u32) -> u32 {
    let p = e.mem.alloc(0x400);
    for i in 0..0x100 {
        e.mem.set_u32(p + i * 4, word);
    }
    p
}
fn linked(e: &mut Engine, word: u32, offset: u32) -> u32 {
    let p = record(e, word);
    let target = record(e, word);
    e.mem.set_u32(p + offset, target);
    p
}

#[test]
fn bhk_world_increment_batch_add() {
    Diff::new(entry!(
        0x00c6_6300,
        scalar::bhk_world_increment_batch_add(Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn bhk_world_increment_batch_remove() {
    Diff::new(entry!(
        0x00c6_6310,
        scalar::bhk_world_increment_batch_remove(Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn update_ragdoll_state() {
    Diff::new(entry!(0x00c7_47d0, scalar::update_ragdoll_state(u32, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn select_ragdoll_flag() {
    Diff::new(entry!(
        0x00c7_4820,
        scalar::select_ragdoll_flag(u32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3, c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn set_ragdoll_slot() {
    Diff::new(entry!(0x00c7_4890, scalar::set_ragdoll_slot(u32, u32, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn begin_ragdoll_update() {
    Diff::new(entry!(0x00c7_48b0, scalar::begin_ragdoll_update(u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_key_and_value() {
    Diff::new(entry!(
        0x00c7_5f60,
        scalar::set_key_and_value(u32, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![c.word(0), record(e, c.word(0)), c.word(0) & 3, c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn lookup_ragdoll_entry() {
    Diff::new(entry!(0x00c7_62f0, scalar::lookup_ragdoll_entry(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![{
                let root = record(e, 0);
                if c.word(0) != 0 {
                    let list = linked(e, 0, 32);
                    let data = linked(e, 0, 0);
                    let item = e.mem.u32(data);
                    let inner = record(e, c.word(0));
                    e.mem.set_u32(item + 8, inner);
                    e.mem.set_u32(list + 8, data);
                    e.mem.set_u32(root + 72, list);
                }
                root
            }]
        })
        .run()
        .assert_same();
}

#[test]
fn first_ragdoll_property() {
    Diff::new(entry!(0x00c7_6320, scalar::first_ragdoll_property(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![{
                let root = record(e, 0);
                if c.word(0) != 0 {
                    let list = linked(e, 0, 32);
                    let data = linked(e, 0, 0);
                    let item = e.mem.u32(data);
                    let inner = record(e, c.word(0));
                    e.mem.set_u32(item + 8, inner);
                    e.mem.set_u32(list + 8, data);
                    e.mem.set_u32(root + 72, list);
                }
                root
            }]
        })
        .run()
        .assert_same();
}

#[test]
fn bhk_shape_copy_cinfo() {
    Diff::new(entry!(0x00c8_4e20, scalar::bhk_shape_copy_cinfo(Ptr, Ptr)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let v = c.word(0);
            let shape = if v == 0 {
                record(e, 0)
            } else {
                linked(e, v, 8)
            };
            vec![shape, record(e, !v)]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_motion_set_deactivation_class() {
    Diff::new(entry!(
        0x00c8_6420,
        scalar::hkp_motion_set_deactivation_class(Ptr, u8)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn reject_query() {
    Diff::new(entry!(0x00c9_a420, scalar::reject_query(u32, u32) -> bool))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_phantom_callback_shape_cast_ray_impl() {
    Diff::new(entry!(0x00c9_e3d0, scalar::hkp_phantom_callback_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0)),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn hkp_shape_phantom_get_motion_state() {
    Diff::new(entry!(0x00c9_e810, scalar::hkp_shape_phantom_get_motion_state(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_monitor_stream_reset() {
    Diff::new(entry!(0x00cb_0da0, scalar::hk_monitor_stream_reset(Ptr)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_reader_tell() {
    Diff::new(entry!(0x00cb_15a0, scalar::hk_stream_reader_tell(Ptr) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_writer_tell() {
    Diff::new(entry!(0x00cb_15e0, scalar::hk_stream_writer_tell(Ptr) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_writer_seek_tell_supported() {
    Diff::new(entry!(0x00cb_15f0, scalar::hk_stream_writer_seek_tell_supported(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_set_body_to_notify() {
    Diff::new(entry!(0x00cb_8a90, scalar::hkp_limited_hinge_constraint_data_set_body_to_notify(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),c.word(0)]}).run().assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_get_notified_body_index() {
    Diff::new(entry!(0x00cb_8ab0, scalar::hkp_limited_hinge_constraint_data_get_notified_body_index(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_get_runtime_info() {
    Diff::new(entry!(
        0x00cb_8b10,
        scalar::hkp_limited_hinge_constraint_data_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_constraint_data_set_body_to_notify() {
    Diff::new(
        entry!(0x00cb_e1b0, scalar::hkp_hinge_constraint_data_set_body_to_notify(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_constraint_data_get_notified_body_index() {
    Diff::new(
        entry!(0x00cb_e1d0, scalar::hkp_hinge_constraint_data_get_notified_body_index(Ptr) -> u32),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_constraint_data_get_runtime_info() {
    Diff::new(entry!(
        0x00cb_e1e0,
        scalar::hkp_hinge_constraint_data_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_memory_allocator_can_alloc_total() {
    Diff::new(entry!(0x00cb_f270, scalar::hk_memory_allocator_can_alloc_total(Ptr, u32) -> bool))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_collision_filter_num_shape_key_hits_limit_breached() {
    Diff::new(entry!(0x00cb_fb90, scalar::hkp_collision_filter_num_shape_key_hits_limit_breached(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn hk_memory_track_stream_writer_tell() {
    Diff::new(entry!(0x00cc_0680, scalar::hk_memory_track_stream_writer_tell(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let v = c.word(0);
            vec![linked(e, v, 8)]
        })
        .run()
        .assert_same();
}

#[test]
fn bhk_extended_mesh_shape_data_is_equal() {
    Diff::new(entry!(0x00cc_ba20, scalar::bhk_extended_mesh_shape_data_is_equal(Ptr, u32) -> bool))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_paired_values() {
    Diff::new(entry!(0x00cd_06c0, scalar::set_paired_values(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hka_raycast_interface_cast_ray() {
    Diff::new(entry!(0x00cd_8800, scalar::hka_raycast_interface_cast_ray(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0)),c.word(0),c.word(0),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn hka_raycast_interface_cast_ray_ov2() {
    Diff::new(entry!(0x00cd_8810, scalar::hka_raycast_interface_cast_ray_ov2(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0)),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn hkp_malleable_constraint_data_get_wrapped_constraint_data() {
    Diff::new(entry!(0x00cd_f6c0, scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn constraint_child() {
    Diff::new(entry!(0x00cd_f6d0, scalar::constraint_child(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_priority() {
    Diff::new(entry!(0x00cf_3070, scalar::set_priority(Ptr, u8)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 48), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn get_entity_value() {
    Diff::new(entry!(0x00cf_3dd0, scalar::get_entity_value(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let v = c.word(0);
            let pair = linked(e, v, 20);
            let first = e.mem.u32(pair + 20);
            if v == 2 {
                e.mem.set_u8(first + 0xe8, 5);
            }
            let second = record(e, !v);
            e.mem.set_u32(pair + 24, second);
            vec![pair]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_collision_bit() {
    Diff::new(entry!(0x00cf_4f00, scalar::clear_collision_bit(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 63])
        .run()
        .assert_same();
}

#[test]
fn set_collision_bit() {
    Diff::new(entry!(0x00cf_4f30, scalar::set_collision_bit(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 63])
        .run()
        .assert_same();
}

#[test]
fn read_key_first() {
    Diff::new(entry!(0x00cf_5070, scalar::read_key_first(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 8), c.word(0) & 3, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn read_key_second() {
    Diff::new(entry!(0x00cf_5080, scalar::read_key_second(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 8), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn store_indexed_word() {
    Diff::new(entry!(
        0x00cf_50a0,
        scalar::store_indexed_word(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![linked(e, c.word(0), 24), c.word(0) & 3, c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn adjusted_entry_count() {
    Diff::new(entry!(0x00cf_5830, scalar::adjusted_entry_count(Ptr) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn finish_loaded_object() {
    Diff::new(entry!(0x00cf_69a0, scalar::finish_loaded_object(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_default_convex_list_filter_get_convex_list_collision_type() {
    Diff::new(entry!(0x00cf_6dc0, scalar::hkp_default_convex_list_filter_get_convex_list_collision_type(Ptr, u32, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{let v=c.word(0);vec![0,0,linked(e,v&3,0),linked(e,v,0)]}).run()
        .assert_same();
}

#[test]
fn retain_data() {
    Diff::new(entry!(0x00cf_b070, scalar::retain_data(u32, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![1, 2, c.word(0), 3, 4])
        .run()
        .assert_same();
}

#[test]
fn set_dispatch_flag() {
    Diff::new(entry!(0x00cf_b1e0, scalar::set_dispatch_flag(Ptr, u8)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![e.mem.alloc(0x1e30), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn smaller_word() {
    Diff::new(entry!(0x00cf_cb80, scalar::smaller_word(u16, u16) -> u16))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), 0x1234])
        .run()
        .assert_same();
}

#[test]
fn hkp_collidable_bounding_volume_data_constructor() {
    Diff::new(
        entry!(0x00d0_1a60, scalar::hkp_collidable_bounding_volume_data_constructor(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn compare_indirect_keys() {
    Diff::new(entry!(0x00d0_2220, scalar::compare_indirect_keys(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                {
                    let root = record(e, c.word(0));
                    let inner = linked(e, c.word(0), 0);
                    e.mem.set_u32(root + 72, inner);
                    root
                },
                {
                    let root = record(e, 1);
                    let inner = linked(e, 1, 0);
                    e.mem.set_u32(root + 72, inner);
                    root
                },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn read_job_data() {
    Diff::new(entry!(0x00d0_4440, scalar::read_job_data(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 24)])
        .run()
        .assert_same();
}

#[test]
fn set_job_handlers() {
    Diff::new(entry!(
        0x00d0_44c0,
        scalar::set_job_handlers(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        vec![
            record(e, c.word(0)),
            c.word(0) & 3,
            c.word(0),
            0x1234,
            c.word(0),
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_simulation_island_add_callback_request() {
    Diff::new(entry!(
        0x00d0_7100,
        scalar::hkp_simulation_island_add_callback_request(Ptr, Ptr, u8)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        let v = c.word(0);
        vec![0, linked(e, 0, 48), v]
    })
    .run()
    .assert_same();
}

#[test]
fn compare_object_keys() {
    Diff::new(entry!(0x00d0_81f0, scalar::compare_object_keys(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 4), linked(e, 1, 4)])
        .run()
        .assert_same();
}

#[test]
fn set_batch_size() {
    Diff::new(entry!(0x00d0_8390, scalar::set_batch_size(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn assign_batch_buffer() {
    Diff::new(entry!(0x00d0_83a0, scalar::assign_batch_buffer(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn read_job_flag() {
    Diff::new(entry!(0x00d0_a1e0, scalar::read_job_flag(Ptr) -> u8))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn write_job_flag() {
    Diff::new(entry!(0x00d0_a1f0, scalar::write_job_flag(Ptr, u8)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn mark_job_ready() {
    Diff::new(entry!(0x00d0_a290, scalar::mark_job_ready(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn propagate_job_flag() {
    Diff::new(entry!(0x00d0_a2b0, scalar::propagate_job_flag(Ptr, Ptr)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn is_enabled() {
    Diff::new(entry!(0x00d0_ad80, scalar::is_enabled(Ptr) -> bool))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_disabled() {
    Diff::new(entry!(0x00d0_ad90, scalar::set_disabled(Ptr, u8)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn compare_keys() {
    Diff::new(entry!(0x00d0_b5d0, scalar::compare_keys(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, 1)])
        .run()
        .assert_same();
}

#[test]
fn compare_shape_keys() {
    Diff::new(entry!(0x00d0_bc60, scalar::compare_shape_keys(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                record(e, c.word(0)),
                record(e, c.word(0)),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize_reference() {
    Diff::new(entry!(0x00d1_07b0, scalar::initialize_reference(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn larger_halfword() {
    Diff::new(entry!(0x00d1_9d70, scalar::larger_halfword(u16, u16) -> u16))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), 0x1234])
        .run()
        .assert_same();
}

#[test]
fn indexed_data_address() {
    Diff::new(entry!(0x00d1_bb40, scalar::indexed_data_address(Ptr, u16) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn hkp_constraint_data_get_solver_results() {
    Diff::new(entry!(0x00d2_1a50, scalar::hkp_constraint_data_get_solver_results(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_default_error_section_end() {
    Diff::new(entry!(
        0x00d2_b5b0,
        scalar::hk_default_error_section_end(Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_reader_mark_supported() {
    Diff::new(
        entry!(0x00d2_bb10, scalar::hk_buffered_stream_reader_mark_supported(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_reader_set_mark() {
    Diff::new(entry!(0x00d2_bb20, scalar::hk_buffered_stream_reader_set_mark(Ptr, u32) -> bool))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_buffered_stream_reader_rewind_to_mark() {
    Diff::new(entry!(0x00d2_bb40, scalar::hk_buffered_stream_reader_rewind_to_mark(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_stdio_stream_reader_is_ok() {
    Diff::new(entry!(0x00d2_bd00, scalar::hk_stdio_stream_reader_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_stdio_stream_reader_mark_supported() {
    Diff::new(entry!(0x00d2_bd10, scalar::hk_stdio_stream_reader_mark_supported(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hk_stdio_stream_reader_seek_tell_supported() {
    Diff::new(
        entry!(0x00d2_bd20, scalar::hk_stdio_stream_reader_seek_tell_supported(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_cpu_job_thread_pool_cinfo_construct() {
    Diff::new(entry!(0x00d2_d380, scalar::hk_cpu_job_thread_pool_cinfo_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn get_agent_1n_track() {
    Diff::new(entry!(0x00d3_2ac0, scalar::get_agent_1n_track(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn get_agent_1n_track_ov2() {
    Diff::new(entry!(0x00d3_2ad0, scalar::get_agent_1n_track_ov2(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_get_shape_type_name() {
    Diff::new(entry!(0x00d4_64f0, scalar::hk_get_shape_type_name(u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn memory_track_stream_reader_skip() {
    Diff::new(entry!(0x00d4_6c80, scalar::memory_track_stream_reader_skip(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn memory_track_stream_reader_is_ok() {
    Diff::new(entry!(0x00d4_6ca0, scalar::memory_track_stream_reader_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let v = c.word(0);
            vec![linked(e, v, 8), e.mem.alloc(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_registry_object() {
    Diff::new(entry!(
        0x00d4_8350,
        scalar::finish_registry_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn initialize_loaded_object() {
    Diff::new(entry!(0x00d4_95a0, scalar::initialize_loaded_object(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn get_height_at_impl() {
    Diff::new(entry!(0x00d4_9600, scalar::get_height_at_impl(Ptr, u32, u32) -> f32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                {
                    let p = linked(e, c.word(0), 0x60);
                    e.mem.set_u32(p + 0x68, 4);
                    e.mem.set_u32(p + 16, 4);
                    p
                },
                c.word(0) & 3,
                c.word(0) & 3,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_storage_sampled_height_field_shape_calc_size_for_spu() {
    Diff::new(entry!(0x00d4_96b0, scalar::hkp_storage_sampled_height_field_shape_calc_size_for_spu(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|_,c|{vec![c.word(0),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn count_primitive_indices() {
    Diff::new(entry!(0x00d4_9c20, scalar::count_primitive_indices(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_wheel_constraint_data_get_runtime_info() {
    Diff::new(entry!(
        0x00d4_e580,
        scalar::hkp_wheel_constraint_data_get_runtime_info(Ptr, u8, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_data_get_runtime_info() {
    Diff::new(entry!(
        0x00d4_f090,
        scalar::hkp_stiff_spring_constraint_data_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_data_is_valid() {
    Diff::new(
        entry!(0x00d4_f0c0, scalar::hkp_stiff_spring_constraint_data_is_valid(Ptr, Ptr) -> u32),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn prismatic_get_runtime_info() {
    Diff::new(entry!(
        0x00d4_f8a0,
        scalar::prismatic_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn get_runtime_info() {
    Diff::new(entry!(0x00d5_03a0, scalar::get_runtime_info(Ptr, u32, Ptr)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn get_scheme() {
    Diff::new(entry!(0x00d5_04f0, scalar::get_scheme(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_hinge_limits_data_get_runtime_info() {
    Diff::new(entry!(
        0x00d5_2f30,
        scalar::hkp_hinge_limits_data_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_socket_chain_data_get_constraint_info() {
    Diff::new(entry!(
        0x00d5_3ca0,
        scalar::hkp_ball_socket_chain_data_get_constraint_info(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_socket_chain_data_get_runtime_info() {
    Diff::new(entry!(
        0x00d5_3cf0,
        scalar::hkp_ball_socket_chain_data_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_and_socket_constraint_data_set_body_to_notify() {
    Diff::new(entry!(
        0x00d5_41f0,
        scalar::hkp_ball_and_socket_constraint_data_set_body_to_notify(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_and_socket_constraint_data_get_notified_body_index() {
    Diff::new(entry!(0x00d5_4200, scalar::hkp_ball_and_socket_constraint_data_get_notified_body_index(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn hkp_ball_and_socket_constraint_data_is_valid() {
    Diff::new(
        entry!(0x00d5_4270, scalar::hkp_ball_and_socket_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn read_shape_flag() {
    Diff::new(entry!(0x00d5_e0c0, scalar::read_shape_flag(Ptr) -> u8))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn next_shape_key() {
    Diff::new(entry!(0x00d5_e2e0, scalar::next_shape_key(Ptr, i32) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn read_shape_index() {
    Diff::new(entry!(0x00d5_e2f0, scalar::read_shape_index(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 48), c.word(0) & 3, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_solver_allocator_can_alloc_single_block() {
    Diff::new(
        entry!(0x00d5_e8a0, scalar::hk_solver_allocator_can_alloc_single_block(Ptr, i32) -> bool),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_solver_allocator_get_memory_statistics() {
    Diff::new(entry!(
        0x00d5_e8c0,
        scalar::hk_solver_allocator_get_memory_statistics(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_solver_allocator_reset_peak_memory_statistics() {
    Diff::new(entry!(
        0x00d5_e8f0,
        scalar::hk_solver_allocator_reset_peak_memory_statistics(Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_allocator_can_alloc_total() {
    Diff::new(
        entry!(0x00d5_fc40, scalar::hk_free_list_allocator_can_alloc_total(Ptr, u32) -> bool),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn initialize_pair() {
    Diff::new(entry!(0x00d6_0500, scalar::initialize_pair(Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), 0x1234])
        .run()
        .assert_same();
}

#[test]
fn clear_result() {
    Diff::new(entry!(
        0x00d6_0530,
        scalar::clear_result(Ptr, Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        vec![
            record(e, c.word(0)),
            record(e, c.word(0)),
            c.word(0),
            c.word(0),
            c.word(0),
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_world_viewer_base_get_consumable_commands() {
    Diff::new(entry!(
        0x00d6_0b90,
        scalar::hkp_world_viewer_base_get_consumable_commands(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        vec![
            record(e, c.word(0)),
            record(e, c.word(0)),
            record(e, c.word(0)),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn set_type_descriptor() {
    Diff::new(entry!(
        0x00d6_6bd0,
        scalar::set_type_descriptor(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        vec![
            record(e, c.word(0)),
            record(e, c.word(0)),
            record(e, c.word(0)),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn read_registry_slot() {
    Diff::new(entry!(0x00d6_9180, scalar::read_registry_slot() -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            e.map(0x0126_9000, 4096);
            e.mem.set_u32(0x0126_9010, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_simple_contact_constraint_data_add_a_little_surface_viscosity() {
    Diff::new(entry!(
        0x00d7_2090,
        scalar::hk_simple_contact_constraint_data_add_a_little_surface_viscosity(Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn clear_pair() {
    Diff::new(entry!(0x00d7_33e0, scalar::clear_pair(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn point_to_plane_get_runtime_info() {
    Diff::new(entry!(
        0x00d8_4780,
        scalar::point_to_plane_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn buffer_has_room() {
    Diff::new(entry!(0x00d8_8310, scalar::buffer_has_room(Ptr, Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                record(e, c.word(0)),
                c.word(0),
                c.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_simple_contact_constraint_data_get_runtime_info() {
    Diff::new(entry!(0x00d9_27d0, scalar::hkp_simple_contact_constraint_data_get_runtime_info(Ptr, u32, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),c.word(0),record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn hkp_simple_contact_constraint_data_is_valid() {
    Diff::new(
        entry!(0x00d9_2800, scalar::hkp_simple_contact_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_deferred_constraint_owner_add_constraint_to_critical_locked_island() {
    Diff::new(entry!(
        0x00d9_3330,
        scalar::hkp_deferred_constraint_owner_add_constraint_to_critical_locked_island(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_deferred_constraint_owner_remove_constraint_from_critical_locked_island() {
    Diff::new(entry!(
        0x00d9_3340,
        scalar::hkp_deferred_constraint_owner_remove_constraint_from_critical_locked_island(
            Ptr, u32
        )
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_deferred_constraint_owner_add_callback_request() {
    Diff::new(entry!(
        0x00d9_3350,
        scalar::hkp_deferred_constraint_owner_add_callback_request(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        vec![
            linked(e, c.word(0), 48),
            linked(e, c.word(0), 48),
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn triangle_record_address() {
    Diff::new(entry!(0x00d9_a4c0, scalar::triangle_record_address(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn packed_record_address() {
    Diff::new(entry!(0x00d9_a4d0, scalar::packed_record_address(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn hkp_collidable_mediator_get_num_primitives() {
    Diff::new(entry!(0x00d9_e000, scalar::hkp_collidable_mediator_get_num_primitives(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 8)])
        .run()
        .assert_same();
}

#[test]
fn hkp_collidable_mediator_get_primitive_id() {
    Diff::new(
        entry!(0x00d9_e010, scalar::hkp_collidable_mediator_get_primitive_id(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        let v = c.word(0);
        let mediator = linked(e, 0, 8);
        let list = e.mem.u32(mediator + 8);
        let data = record(e, v);
        e.mem.set_u32(list, data);
        vec![mediator, v & 3]
    })
    .run()
    .assert_same();
}

#[test]
fn equal_triplet() {
    Diff::new(entry!(0x00d9_e2b0, scalar::equal_triplet(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0)), record(e, 1)])
        .run()
        .assert_same();
}

#[test]
fn finish_loaded_shape() {
    Diff::new(entry!(0x00d9_f6d0, scalar::finish_loaded_shape(u32, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_collision_agent_invalidate_tim() {
    Diff::new(entry!(
        0x00d9_fca0,
        scalar::hkp_collision_agent_invalidate_tim(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_collision_agent_warp_time() {
    Diff::new(entry!(
        0x00d9_fcb0,
        scalar::hkp_collision_agent_warp_time(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), c.word(0), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_collision_agent_remove_point() {
    Diff::new(entry!(
        0x00d9_fcc0,
        scalar::hkp_collision_agent_remove_point(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_collision_agent_commit_potential() {
    Diff::new(entry!(
        0x00d9_fcd0,
        scalar::hkp_collision_agent_commit_potential(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_collision_agent_create_zombie() {
    Diff::new(entry!(
        0x00d9_fce0,
        scalar::hkp_collision_agent_create_zombie(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn finish_loaded_record() {
    Diff::new(entry!(0x00da_0680, scalar::finish_loaded_record(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_simple_localframe_set_parent_frame() {
    Diff::new(entry!(
        0x00da_0850,
        scalar::hk_simple_localframe_set_parent_frame(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_simple_localframe_get_name() {
    Diff::new(entry!(0x00da_0890, scalar::hk_simple_localframe_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_finish_loaded_object() {
    Diff::new(entry!(
        0x00da_08e0,
        scalar::hkp_keyframed_rigid_motion_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_max_size_motion_finish_loaded_object() {
    Diff::new(entry!(
        0x00da_0920,
        scalar::hkp_max_size_motion_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_single_shape_container_finish_loaded_object() {
    Diff::new(entry!(
        0x00da_0b10,
        scalar::hkp_single_shape_container_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_flag_cd_body_pair_collector_add_cd_body_pair() {
    Diff::new(entry!(
        0x00da_fc80,
        scalar::hkp_flag_cd_body_pair_collector_add_cd_body_pair(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn initialize_patch() {
    Diff::new(entry!(0x00db_7ab0, scalar::initialize_patch(Ptr, u32, u32, u32) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), 0x1234, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn read_patch_entry() {
    Diff::new(entry!(0x00db_7cf0, scalar::read_patch_entry(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 16), c.word(0) & 3, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn zero_real() {
    Diff::new(entry!(0x00db_ba10, scalar::zero_real(Ptr, u32) -> f32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_data_array_impl_as_half() {
    Diff::new(entry!(0x00db_ba20, scalar::hk_data_array_impl_as_half(Ptr, Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn int_array_implementation_set_int64() {
    Diff::new(entry!(
        0x00dc_a2d0,
        scalar::int_array_implementation_set_int64(u32, i32, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        let v = c.word(0);
        vec![linked(e, v, 12), v & 3, v, !v]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_save_contact_points_util_get_serialized_agent_type() {
    Diff::new(entry!(0x00dc_d4d0, scalar::hkp_save_contact_points_util_get_serialized_agent_type(u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|_,c|{vec![c.word(0)]}).run().assert_same();
}

#[test]
fn indexed_record_offset() {
    Diff::new(entry!(0x00dd_13e0, scalar::indexed_record_offset(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn hkp_mopp_shape_mediator_get_primitive_properties() {
    Diff::new(entry!(0x00dd_51f0, scalar::hkp_mopp_shape_mediator_get_primitive_properties(Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0)),record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn hkp_mopp_cached_shape_mediator_get_primitive_properties() {
    Diff::new(entry!(0x00dd_55d0, scalar::hkp_mopp_cached_shape_mediator_get_primitive_properties(Ptr, u32, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),c.word(0),record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn set_packed_field() {
    Diff::new(entry!(0x00dd_cdd0, scalar::set_packed_field(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn read_packed_field() {
    Diff::new(entry!(0x00dd_cdf0, scalar::read_packed_field(u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_shape_display_builder_environment_constructor() {
    Diff::new(
        entry!(0x00dd_fb70, scalar::hkp_shape_display_builder_environment_constructor(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_display_builder_constructor() {
    Diff::new(entry!(0x00dd_fb80, scalar::hkp_shape_display_builder_constructor(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn read_first_level() {
    Diff::new(entry!(0x00de_4910, scalar::read_first_level(Ptr) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn first_vector() {
    Diff::new(entry!(0x00de_4de0, scalar::first_vector(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn second_vector() {
    Diff::new(entry!(0x00de_4df0, scalar::second_vector(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn third_vector() {
    Diff::new(entry!(0x00de_4e00, scalar::third_vector(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn fourth_vector() {
    Diff::new(entry!(0x00de_4e10, scalar::fourth_vector(Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn read_second_level() {
    Diff::new(entry!(0x00de_5360, scalar::read_second_level(Ptr) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn point_to_path_get_runtime_info() {
    Diff::new(entry!(
        0x00de_e720,
        scalar::point_to_path_get_runtime_info(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn point_to_path_get_constraint_info() {
    Diff::new(entry!(
        0x00de_e7f0,
        scalar::point_to_path_get_constraint_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn pulley_get_runtime_info() {
    Diff::new(entry!(
        0x00de_ef60,
        scalar::pulley_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer() {
    Diff::new(entry!(0x00df_3110, scalar::hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn finish_loaded_array() {
    Diff::new(entry!(0x00df_64d0, scalar::finish_loaded_array(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn finish_loaded_storage() {
    Diff::new(entry!(0x00df_6500, scalar::finish_loaded_storage(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_simple_localframe_get_child_frame() {
    Diff::new(entry!(0x00df_6690, scalar::hk_simple_localframe_get_child_frame(Ptr, i32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 80), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn has_inner_items() {
    Diff::new(entry!(0x00df_6a40, scalar::has_inner_items(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 8), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn has_nested_items() {
    Diff::new(entry!(0x00df_7210, scalar::has_nested_items(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 16), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn copy_flag() {
    Diff::new(entry!(0x00df_8910, scalar::copy_flag(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_compressed_sampled_height_field_shape_get_triangle_flip_impl() {
    Diff::new(entry!(0x00e0_1140, scalar::hkp_compressed_sampled_height_field_shape_get_triangle_flip_impl(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0))]}).run().assert_same();
}

#[test]
fn hkp_compressed_sampled_height_field_shape_get_height_at_impl() {
    Diff::new(entry!(0x00e0_1150, scalar::hkp_compressed_sampled_height_field_shape_get_height_at_impl(Ptr, i32, i32) -> f32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![{let p=linked(e,c.word(0),0x60);e.mem.set_u32(p+0x68,4);e.mem.set_u32(p+16,4);p},c.word(0) & 3,c.word(0) & 3]}).run().assert_same();
}

#[test]
fn hk_memory_mesh_shape_get_name() {
    Diff::new(entry!(0x00e0_1500, scalar::hk_memory_mesh_shape_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn are_members_compatible() {
    Diff::new(entry!(0x00e0_32d0, scalar::are_members_compatible(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                record(e, c.word(0)),
                record(e, c.word(0)),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_mopp_default_splitter_get_free_nodes() {
    Diff::new(entry!(0x00e0_a0a0, scalar::hkp_mopp_default_splitter_get_free_nodes(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_primitive_drawer_set_display_handler() {
    Diff::new(entry!(
        0x00e1_0a10,
        scalar::hkp_primitive_drawer_set_display_handler(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn initialize_inline_buffer() {
    Diff::new(entry!(0x00e2_47a0, scalar::initialize_inline_buffer(u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn copy_transform_fields() {
    Diff::new(entry!(
        0x00e2_baa0,
        scalar::copy_transform_fields(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_memory_resource_container_get_name() {
    Diff::new(entry!(0x00e2_df60, scalar::hk_memory_resource_container_get_name(Ptr, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_get_num_data_chunks() {
    Diff::new(entry!(0x00e2_f8c0, scalar::hka_wavelet_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![{let p=record(e,c.word(0));e.mem.set_u32(p+44,2);p},c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_get_full_cache_key() {
    Diff::new(entry!(0x00e2_f9f0, scalar::hka_wavelet_compressed_animation_get_full_cache_key(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![{let p=record(e,c.word(0));e.mem.set_u32(p+44,2);p},c.word(0)]}).run().assert_same();
}

#[test]
fn pack_three_indices() {
    Diff::new(entry!(0x00e3_0f20, scalar::pack_three_indices(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), 0x1234, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn pack_two_bits() {
    Diff::new(entry!(0x00e3_0f40, scalar::pack_two_bits(u8, u8) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|_, c| vec![c.word(0), 0x1234])
        .run()
        .assert_same();
}

#[test]
fn compressed_storage_size() {
    Diff::new(entry!(0x00e3_3330, scalar::compressed_storage_size(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn compare_sizes() {
    Diff::new(entry!(0x00e3_6100, scalar::compare_sizes(Ptr, Ptr)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_stiff_spring_chain_data_get_constraint_info() {
    Diff::new(entry!(
        0x00e3_af40,
        scalar::hkp_stiff_spring_chain_data_get_constraint_info(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_stiff_spring_chain_data_get_runtime_info() {
    Diff::new(entry!(
        0x00e3_af80,
        scalar::hkp_stiff_spring_chain_data_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn hkp_rotational_constraint_data_get_runtime_info() {
    Diff::new(entry!(
        0x00e3_b520,
        scalar::hkp_rotational_constraint_data_get_runtime_info(u32, u32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![c.word(0), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn powered_chain_get_constraint_info() {
    Diff::new(entry!(
        0x00e3_b720,
        scalar::powered_chain_get_constraint_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn powered_chain_get_runtime_info() {
    Diff::new(entry!(
        0x00e3_b770,
        scalar::powered_chain_get_runtime_info(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn set_table_tag() {
    Diff::new(entry!(0x00e3_c240, scalar::set_table_tag(Ptr, u32, u16)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 36), c.word(0) & 3, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn set_mesh_flag() {
    Diff::new(entry!(0x00e3_c260, scalar::set_mesh_flag(Ptr, u8)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_multi_ray_shape_cast_ray_impl() {
    Diff::new(
        entry!(0x00e3_c610, scalar::hkp_multi_ray_shape_cast_ray_impl(Ptr, Ptr, u32, u32) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        vec![
            record(e, c.word(0)),
            record(e, c.word(0)),
            c.word(0),
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn set_shape_tag() {
    Diff::new(entry!(0x00e3_d060, scalar::set_shape_tag(Ptr, u32, u16)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let v = c.word(0);
            let p = linked(e, 0, 0x6c);
            e.mem.set_u32(p + 28, 4);
            e.mem.set_u32(p + 32, 15);
            e.mem.set_u32(p + 36, 15);
            let entries = record(e, 0);
            e.mem.set_u32(p + 0x78, entries);
            e.mem
                .set_u16(entries + 0x44, if v == 2 { 1 } else { 0xffff });
            for row in [0, 0x50] {
                let target = record(e, 0);
                e.mem.set_u32(entries + row + 0x34, target);
            }
            vec![p, v & 0x1f | if v == 2 { 16 } else { 0 }, v]
        })
        .run()
        .assert_same();
}

#[test]
fn set_collection_flag() {
    Diff::new(entry!(0x00e3_d0d0, scalar::set_collection_flag(Ptr, u8)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_vehicle_ray_cast_wheel_collide_set_collision_filter_info() {
    Diff::new(entry!(
        0x00e4_1f10,
        scalar::hkp_vehicle_ray_cast_wheel_collide_set_collision_filter_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        let v = c.word(0);
        let wheel = if v == 0 {
            record(e, 0)
        } else {
            linked(e, 0, 16)
        };
        vec![wheel, v]
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_mask() {
    Diff::new(entry!(0x00e4_2940, scalar::simulation_mask(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 124)])
        .run()
        .assert_same();
}

#[test]
fn calc_is_reversing() {
    Diff::new(entry!(0x00e4_3c00, scalar::calc_is_reversing(Ptr, Ptr, Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                record(e, c.word(0)),
                record(e, c.word(0)),
                record(e, c.word(0)),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn update_flags() {
    Diff::new(entry!(0x00e4_50b0, scalar::update_flags(Ptr, u32)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_first_person_gun_get_name() {
    Diff::new(entry!(0x00e4_63b0, scalar::hkp_first_person_gun_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn hkp_disable_entity_collision_filter_is_collision_enabled_ov3() {
    Diff::new(entry!(0x00e4_6780, scalar::hkp_disable_entity_collision_filter_is_collision_enabled_ov3(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0)),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn accept_shape_pair() {
    Diff::new(entry!(0x00e4_6790, scalar::accept_shape_pair(Ptr, Ptr, u32, u32, u32, u32) -> Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                record(e, c.word(0)),
                c.word(0),
                c.word(0),
                c.word(0),
                c.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_disable_entity_collision_filter_is_collision_enabled_ov4() {
    Diff::new(entry!(0x00e4_67a0, scalar::hkp_disable_entity_collision_filter_is_collision_enabled_ov4(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),record(e,c.word(0)),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0)]}).run().assert_same();
}

#[test]
fn accept_filter_pair() {
    Diff::new(entry!(0x00e4_67b0, scalar::accept_filter_pair(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                record(e, c.word(0)),
                record(e, c.word(0)),
                c.word(0),
                c.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn inverted_bit() {
    Diff::new(entry!(0x00e4_8550, scalar::inverted_bit(Ptr, u32, i32, u32) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            vec![
                {
                    let root = record(e, c.word(0));
                    let inner = linked(e, c.word(0), 0);
                    e.mem.set_u32(root + 20, inner);
                    root
                },
                record(e, c.word(0)),
                c.word(0) & 63,
                c.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_convex_vertices_connectivity_clear() {
    Diff::new(entry!(
        0x00e4_8de0,
        scalar::hkp_convex_vertices_connectivity_clear(Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn next_combined_index() {
    Diff::new(entry!(0x00e4_9100, scalar::next_combined_index(Ptr, i32) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 8), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn hk_calc_quantized_size() {
    Diff::new(entry!(0x00e5_1da0, scalar::hk_calc_quantized_size(i32, Ptr) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![c.word(0), record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn read_mesh_count() {
    Diff::new(entry!(0x00e6_0650, scalar::read_mesh_count(Ptr) -> u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn next_mesh_index() {
    Diff::new(entry!(0x00e6_0680, scalar::next_mesh_index(Ptr, i32) -> i32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 3])
        .run()
        .assert_same();
}

#[test]
fn hk_mesh_primitive_util_calculate_num_indices() {
    Diff::new(
        entry!(0x00e6_0cb0, scalar::hk_mesh_primitive_util_calculate_num_indices(u32, u32) -> u32),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|_, c| vec![c.word(0), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn clear_mesh_storage() {
    Diff::new(entry!(0x00e6_5e70, scalar::clear_mesh_storage(Ptr)))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn clear_entry_return_data() {
    Diff::new(entry!(0x00cf_b050, scalar::clear_entry_return_data(u32, Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Word])
        .setup(|e, c| vec![0x4321, record(e, !c.word(0)), c.word(0)])
        .run()
        .assert_same();
}
