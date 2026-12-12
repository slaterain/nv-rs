//! Reflection across a base and a derived class, with nested records and defaults.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{member_access, reflection, HAVOK};
struct Scene {
    class: u32,
    parent: u32,
    attributes: u32,
    writer: u32,
    out: u32,
    name: u32,
    index: u32,
    mode: u32,
}
fn scene(e: &mut Engine, mode: u32) -> Scene {
    let class = e.mem.alloc(48);
    let parent = e.mem.alloc(48);
    let attributes = e.mem.alloc(8);
    let writer = e.mem.alloc(8);
    let out = e.mem.alloc(8);
    let entries = e.mem.alloc(24);
    let properties = e.mem.alloc(12);
    e.mem.set_u16(properties + 8, 4);
    e.mem.set_u32(attributes, entries);
    e.mem.set_u32(attributes + 4, if mode == 0 { 0 } else { 2 });
    e.mem.set_u32(entries, 1);
    e.mem.set_u32(entries + 12, 2);
    e.mem.set_u32(class + 4, if mode == 0 { 0 } else { parent });
    e.mem
        .set_u32(class + 36, if mode == 0 { 0 } else { attributes });
    for (record, id) in [(parent, 1), (class, 2)] {
        let enums = e.mem.alloc(20);
        let members = e.mem.alloc(24);
        let defaults = e.mem.alloc(32);
        e.mem.set_u32(record, id);
        e.mem.set_u32(record + 12, mode % 2);
        e.mem.set_u32(record + 16, enums);
        e.mem.set_u32(record + 20, u32::from(mode != 0));
        e.mem.set_u32(record + 24, members);
        e.mem.set_u32(record + 28, u32::from(mode != 0));
        e.mem
            .set_u32(record + 32, if mode == 3 { 0 } else { defaults });
        e.mem
            .set_u32(defaults, if mode == 4 { u32::MAX } else { 8 });
        e.mem.set_u32(enums, id);
        e.mem.set_u32(members, id);
        if id == 2 {
            e.mem.set_u32(members + 4, parent);
            e.mem.set_u32(members + 8, enums);
        }
        e.mem
            .set_u32(members + 12, [3, 0x218, 0x907, 0x14, 0x1f][mode as usize]);
        e.mem
            .set_u32(members + 16, if mode == 2 { 0x400 } else { 0x80 });
    }
    e.put_vtable(0x0300_0000, &[0, 0, 0, 0, 0x0300_0100]);
    e.mem.set_u32(writer, 0x0300_0000);
    e.register(0x00cb_0fa0, |_, w| Ret {
        eax: u32::from(w[0] != w[1]),
        ..Ret::default()
    });
    e.register_double(0x00d8_68a0, move |_, _| Ret {
        eax: properties,
        ..Ret::default()
    });
    for a in [
        0x00cb_10d0,
        0x00d6_0830,
        0x00d6_0940,
        0x00d6_0900,
        0x00d6_07b0,
        0x00d6_0590,
        0x00db_7600,
        0x00d8_6980,
        0x00db_7870,
        0x00db_7860,
        0x0300_0100,
    ] {
        e.register(a, |_, _| Ret {
            eax: 4,
            ..Ret::default()
        });
    }
    Scene {
        class,
        parent,
        attributes,
        writer,
        out,
        mode,
        name: mode,
        index: [0, 0, 1, 1, 1][mode as usize],
    }
}

#[test]
fn hk_custom_attributes_get_attribute() {
    Diff::new(entry!(0x00d4_6cf0, reflection::hk_custom_attributes_get_attribute(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.attributes, s.name]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_name() {
    Diff::new(entry!(0x00d4_6d40, reflection::hk_class_get_name(Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class]
        })
        .run()
        .assert_same();
}

#[test]
fn is_superclass_of() {
    Diff::new(entry!(0x00d4_6d80, reflection::is_superclass_of(Ptr, Ptr, Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.parent, s.out, if s.mode == 4 { 0 } else { s.class }]
        })
        .goes_by_address(&[0x00d4_6d40, 0x00d4_6d50])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_num_interfaces() {
    Diff::new(entry!(0x00d4_6de0, reflection::hk_class_get_num_interfaces(Ptr) -> i32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class]
        })
        .run()
        .assert_same();
}

#[test]
fn enum_count() {
    Diff::new(entry!(0x00d4_6e30, reflection::enum_count(Ptr) -> i32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class]
        })
        .run()
        .assert_same();
}

#[test]
fn enum_at() {
    Diff::new(entry!(0x00d4_6e50, reflection::enum_at(Ptr, i32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index]
        })
        .goes_by_address(&[0x00d4_6e30])
        .run()
        .assert_same();
}

#[test]
fn enum_named() {
    Diff::new(entry!(0x00d4_6e90, reflection::enum_named(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6e30, 0x00d4_6e50])
        .run()
        .assert_same();
}

#[test]
fn declared_enum_at() {
    Diff::new(entry!(0x00d4_6ee0, reflection::declared_enum_at(Ptr, i32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_num_members() {
    Diff::new(entry!(0x00d4_6f00, reflection::hk_class_get_num_members(Ptr) -> i32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_member() {
    Diff::new(entry!(0x00d4_6f20, reflection::hk_class_get_member(Ptr, i32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index]
        })
        .goes_by_address(&[0x00d4_6f00])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_member_ov2() {
    Diff::new(entry!(0x00d4_6f60, reflection::hk_class_get_member_ov2(Ptr, i32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index]
        })
        .goes_by_address(&[0x00d4_6f20])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_declared_member() {
    Diff::new(entry!(0x00d4_6f80, reflection::hk_class_get_declared_member(Ptr, i32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index]
        })
        .run()
        .assert_same();
}

#[test]
fn declared_member_named() {
    Diff::new(entry!(0x00d4_6f90, reflection::declared_member_named(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6f70, 0x00d4_6f80])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_member_by_name() {
    Diff::new(entry!(0x00d4_6fe0, reflection::hk_class_get_member_by_name(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6f00, 0x00d4_6f20])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_member_index_by_name() {
    Diff::new(entry!(0x00d4_7030, reflection::hk_class_get_member_index_by_name(Ptr, u32) -> i32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6f00, 0x00d4_6f20])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_declared_member_index_by_name() {
    Diff::new(entry!(0x00d4_7080, reflection::hk_class_get_declared_member_index_by_name(Ptr, u32) -> i32)).inputs(&[Input::Of(&[0,1,2,3,4])]).setup(|e,c|{let s=scene(e,c.word(0));vec![s.class,s.name]}).goes_by_address(&[0x00d4_6f70,0x00d4_6f80]).run().assert_same();
}

#[test]
fn set_object_size() {
    Diff::new(entry!(0x00d4_70e0, reflection::set_object_size(Ptr, i32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_class_has_vtable() {
    Diff::new(entry!(0x00d4_70f0, reflection::hk_class_has_vtable(Ptr, Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.out]
        })
        .goes_by_address(&[0x00d4_6d50])
        .run()
        .assert_same();
}

#[test]
fn hk_class_retrieve_member() {
    Diff::new(entry!(0x00d4_7130, reflection::hk_class_retrieve_member(Ptr, i32, Ptr, Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index, s.out, s.out + 4]
        })
        .goes_by_address(&[0x00d4_6f00])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_default() {
    Diff::new(entry!(0x00d4_71c0, reflection::hk_class_get_default(Ptr, i32, Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.index, s.writer]
        })
        .goes_by_address(&[0x00d4_7130])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_attribute() {
    Diff::new(entry!(0x00d4_7260, reflection::hk_class_get_attribute(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6cf0])
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_flags() {
    Diff::new(entry!(0x00d4_7280, reflection::hk_class_get_flags(Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class]
        })
        .run()
        .assert_same();
}

#[test]
fn declared_enum_named() {
    Diff::new(entry!(0x00d4_7300, reflection::declared_enum_named(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6ef0, 0x00d4_6ee0])
        .run()
        .assert_same();
}

#[test]
fn hk_class_write_signature() {
    Diff::new(entry!(
        0x00d4_7490,
        reflection::hk_class_write_signature(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let s = scene(e, c.word(0));
        vec![s.class, s.writer]
    })
    .goes_by_address(&[0x00d8_6920, 0x00d4_7490, 0x00d4_6d50, 0x00d8_6930])
    .run()
    .assert_same();
}

#[test]
fn hk_class_get_signature() {
    Diff::new(entry!(0x00d4_7690, reflection::hk_class_get_signature(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.mode]
        })
        .goes_by_address(&[0x00d4_7490, 0x00d4_6d50])
        .run()
        .assert_same();
}

#[test]
fn initialize_class() {
    Diff::new(entry!(0x00d4_72a0, reflection::initialize_class(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).inputs(&[Input::Of(&[0,1,2,3,4])]).setup(|e,c|{let s=scene(e,c.word(0));vec![s.class,1,2,3,4,5,6,7,8,9,10,11,12,s.mode]}).run().assert_same();
}

#[test]
fn member_bind_member() {
    Diff::new(entry!(
        0x00d8_7130,
        member_access::bind_member(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 0xffff_fff0, u32::MAX])])
    .setup(|e, c| {
        let dest = e.mem.alloc(8);
        let member = e.mem.alloc(24);
        e.mem.set_u16(member + 0x12, 0x23);
        vec![dest, c.word(0), member]
    })
    .run()
    .assert_same();
}

#[test]
fn member_bind_named_member() {
    Diff::new(entry!(
        0x00d8_7150,
        member_access::bind_named_member(Ptr, u32, Ptr, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, c| {
        let dest = e.mem.alloc(8);
        let s = scene(e, c.word(1));
        vec![dest, c.word(0), s.class, s.name]
    })
    .goes_by_address(&[0x00d4_6fe0])
    .run()
    .assert_same();
}

#[test]
fn member_construct() {
    Diff::new(entry!(0x00d8_7180, member_access::construct(Ptr, u32, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0xffff_fff0, u32::MAX])])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            let member = e.mem.alloc(24);
            e.mem.set_u16(member + 0x12, 0x23);
            vec![dest, c.word(0), member]
        })
        .run()
        .assert_same();
}

#[test]
fn member_construct_ov2() {
    Diff::new(entry!(0x00d8_71a0, member_access::construct_ov2(Ptr, Ptr, u32) -> Ptr))
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            let s = scene(e, c.word(1));
            let src = e.mem.alloc(8);
            e.mem.set_u32(src, c.word(0));
            e.mem.set_u32(src + 4, s.class);
            vec![dest, src, s.name]
        })
        .goes_by_address(&[0x00d8_7150])
        .run()
        .assert_same();
}

#[test]
fn member_is_ok() {
    Diff::new(entry!(0x00d8_71e0, member_access::is_ok(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0xffff_fff0, u32::MAX])])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, e.mem.alloc(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_get_address() {
    Diff::new(entry!(0x00d8_7200, member_access::get_address(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0xffff_fff0, u32::MAX])])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest]
        })
        .run()
        .assert_same();
}

#[test]
fn member_as_pointer() {
    Diff::new(entry!(0x00d8_7210, member_access::as_pointer(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_as_cstring() {
    Diff::new(entry!(0x00d8_7220, member_access::as_cstring(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_as_string_ptr() {
    Diff::new(entry!(0x00d8_7230, member_access::as_string_ptr(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_4_ov1() {
    Diff::new(entry!(0x00d8_7250, member_access::element_stride_4_ov1(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_2_ov1() {
    Diff::new(entry!(0x00d8_7260, member_access::element_stride_2_ov1(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_4_ov2() {
    Diff::new(entry!(0x00d8_7270, member_access::element_stride_4_ov2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_4_ov3() {
    Diff::new(entry!(0x00d8_7280, member_access::element_stride_4_ov3(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_8_ov1() {
    Diff::new(entry!(0x00d8_7290, member_access::element_stride_8_ov1(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_8_ov2() {
    Diff::new(entry!(0x00d8_72a0, member_access::element_stride_8_ov2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_4_ov4() {
    Diff::new(entry!(0x00d8_72b0, member_access::element_stride_4_ov4(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_2_ov2() {
    Diff::new(entry!(0x00d8_72c0, member_access::element_stride_2_ov2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_2_ov3() {
    Diff::new(entry!(0x00d8_72d0, member_access::element_stride_2_ov3(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_1_ov1() {
    Diff::new(entry!(0x00d8_72e0, member_access::element_stride_1_ov1(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_element_stride_1_ov2() {
    Diff::new(entry!(0x00d8_72f0, member_access::element_stride_1_ov2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_as_simple_array() {
    Diff::new(entry!(0x00d8_7340, member_access::as_simple_array(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_as_homogeneous_array() {
    Diff::new(entry!(0x00d8_7350, member_access::as_homogeneous_array(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_as_variant() {
    Diff::new(entry!(0x00d8_7360, member_access::as_variant(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_fff0, u32::MAX]),
            Input::Of(&[0, 1, 7, u32::MAX, 0x8000_0001]),
        ])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            e.mem.set_u32(dest, c.word(0));
            vec![dest, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn member_bind_class() {
    Diff::new(entry!(0x00d8_73b0, member_access::bind_class(Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0xffff_fff0, u32::MAX])])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            vec![dest, c.word(0), 0x1234]
        })
        .run()
        .assert_same();
}

#[test]
fn member_copy_class() {
    Diff::new(entry!(0x00d8_73d0, member_access::copy_class(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 0xffff_fff0, u32::MAX])])
        .setup(|e, c| {
            let dest = e.mem.alloc(8);
            let src = e.mem.alloc(8);
            e.mem.set_u32(src, c.word(0));
            e.mem.set_u32(src + 4, 0xabcd);
            vec![dest, src]
        })
        .run()
        .assert_same();
}
