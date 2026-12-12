//! Reverse traversal, mutation during dispatch, profiler exhaustion and island locks.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{callbacks, HAVOK};

fn listeners(e: &mut Engine, array: u32, mode: u32) {
    let data = e.mem.alloc(24);
    e.mem.set_u32(array, data);
    e.mem.set_u32(
        array + 4,
        match mode {
            0 => 0,
            4 => 6,
            _ => 3,
        },
    );
    for i in [0, 2, 3] {
        let obj = e.mem.alloc(12);
        e.mem.set_u32(obj, 0x0300_0000);
        e.mem.set_u32(obj + 4, data + i * 4);
        e.mem.set_u32(obj + 8, array);
        e.mem.set_u32(data + i * 4, obj);
    }
}
fn scene(e: &mut Engine, mode: u32, count: usize, capacity: u32) -> Vec<u32> {
    let w = e.mem.alloc(0x350);
    for offset in (0x11c..=0x1ac).step_by(12) {
        listeners(e, w + offset, mode);
    }
    let stream = e.mem.alloc(16);
    let buf = e.mem.alloc(512);
    e.mem.set_u32(stream + 4, buf);
    e.mem.set_u32(stream + 12, buf + capacity);
    e.map(0x0126_835c, 4);
    e.register_double(0x00fd_f044, move |_, _| Ret {
        eax: stream,
        ..Ret::default()
    });
    let slots = [
        0x0300_0100,
        0x0300_0110,
        0x0300_0120,
        0x0300_0130,
        0x0300_0140,
        0x0300_0150,
        0x0300_0160,
    ];
    e.put_vtable(0x0300_0000, &slots);
    for slot in slots {
        e.register_double(slot, move |e, args| {
            let entry = e.mem.u32(args[0] + 4);
            if mode == 2 {
                e.mem.set_u32(entry, 0);
            }
            if mode == 3 {
                let array = e.mem.u32(args[0] + 8);
                if e.mem.i32(array + 4) == 3 {
                    e.mem.set_i32(array + 4, 2);
                }
            }
            Ret::default()
        });
    }
    let event = e.mem.alloc(0x80);
    for off in [8, 12, 16] {
        e.mem.set_u32(event + off, 0xdead_beef);
    }
    let entities = e.mem.alloc(8);
    e.mem.set_u32(event + 0x48, entities);
    e.mem.set_u32(event + 0x4c, 2);
    for off in [0, 4] {
        let entity = e.mem.alloc(0x220);
        e.mem.set_u32(entities + off, entity);
        if off == 0 {
            let small = e.mem.alloc(8);
            listeners(e, small, mode);
            e.mem.set_u16(small + 6, 10);
            e.mem.set_u32(entity + 0x214, small);
        }
    }
    for off in [0x8c, 0x90, 0xa4] {
        e.mem.set_u32(w + off, 1);
    }
    e.mem.set_u32(w + 0x94, u32::from(mode == 1));
    e.mem.set_u8(w + 0x9c, u8::from(mode == 2));
    for addr in [0x00cf_7c10, 0x00cf_7ae0] {
        e.register(addr, |_, _| Ret::default());
    }
    vec![w, event, 0xabcd][..count].to_vec()
}

#[test]
fn compact_small() {
    Diff::new(entry!(0x00d0_0320, callbacks::compact_small(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let a = e.mem.alloc(8);
            listeners(e, a, c.word(0));
            e.mem.set_u16(a + 6, 25);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn compact_world() {
    Diff::new(entry!(0x00d0_0370, callbacks::compact_world(Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let a = e.mem.alloc(8);
            listeners(e, a, c.word(0));
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn fire_action_added() {
    Diff::new(entry!(0x00d0_03c0, callbacks::fire_action_added(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| scene(e, c.word(0), 2, 0))
        .goes_by_address(&[0x00d0_0370])
        .run()
        .assert_same();
}

#[test]
fn fire_action_removed() {
    Diff::new(entry!(
        0x00d0_0460,
        callbacks::fire_action_removed(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_entity_added() {
    Diff::new(entry!(0x00d0_0500, callbacks::fire_entity_added(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| scene(e, c.word(0), 2, 0))
        .goes_by_address(&[0x00d0_0370])
        .run()
        .assert_same();
}

#[test]
fn fire_entity_removed() {
    Diff::new(entry!(
        0x00d0_05a0,
        callbacks::fire_entity_removed(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_entity_set_motion_type() {
    Diff::new(entry!(
        0x00d0_06e0,
        callbacks::fire_entity_set_motion_type(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_phantom_added() {
    Diff::new(entry!(0x00d0_0780, callbacks::fire_phantom_added(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| scene(e, c.word(0), 2, 0))
        .goes_by_address(&[0x00d0_0370])
        .run()
        .assert_same();
}

#[test]
fn fire_phantom_removed() {
    Diff::new(entry!(
        0x00d0_0820,
        callbacks::fire_phantom_removed(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_constraint_added() {
    Diff::new(entry!(
        0x00d0_0960,
        callbacks::fire_constraint_added(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_constraint_removed() {
    Diff::new(entry!(
        0x00d0_0a00,
        callbacks::fire_constraint_removed(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_island_activated() {
    Diff::new(entry!(
        0x00d0_0fe0,
        callbacks::fire_island_activated(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370, 0x00d0_0320, 0x00c9_1120, 0x00c9_1140])
    .run()
    .assert_same();
}

#[test]
fn fire_inactive_entity_moved() {
    Diff::new(entry!(
        0x00d0_17b0,
        callbacks::fire_inactive_entity_moved(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_entity_shape_set() {
    Diff::new(entry!(
        0x00d0_0640,
        callbacks::fire_entity_shape_set(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_phantom_shape_set() {
    Diff::new(entry!(
        0x00d0_08c0,
        callbacks::fire_phantom_shape_set(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_constraint_violated() {
    Diff::new(entry!(
        0x00d0_0aa0,
        callbacks::fire_constraint_violated(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_constraint_broken() {
    Diff::new(entry!(
        0x00d0_0b40,
        callbacks::fire_constraint_broken(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_constraint_repaired() {
    Diff::new(entry!(
        0x00d0_0bf0,
        callbacks::fire_constraint_repaired(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_point_callback() {
    Diff::new(entry!(
        0x00d0_0ca0,
        callbacks::fire_contact_point_callback(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_constraint_added_callback() {
    Diff::new(entry!(
        0x00d0_0d40,
        callbacks::fire_contact_constraint_added_callback(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_constraint_removed_callback() {
    Diff::new(entry!(
        0x00d0_0de0,
        callbacks::fire_contact_constraint_removed_callback(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_world_deleted() {
    Diff::new(entry!(0x00d0_0e80, callbacks::fire_world_deleted(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| scene(e, c.word(0), 1, 0))
        .goes_by_address(&[0x00d0_0370])
        .run()
        .assert_same();
}

#[test]
fn fire_world_remove_all() {
    Diff::new(entry!(0x00d0_0f30, callbacks::fire_world_remove_all(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| scene(e, c.word(0), 1, 0))
        .goes_by_address(&[0x00d0_0370])
        .run()
        .assert_same();
}

#[test]
fn fire_island_deactivated() {
    Diff::new(entry!(
        0x00d0_11b0,
        callbacks::fire_island_deactivated(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370, 0x00d0_0320, 0x00c9_1120, 0x00c9_1140])
    .run()
    .assert_same();
}

#[test]
fn fire_post_simulation_callback() {
    Diff::new(entry!(
        0x00d0_1380,
        callbacks::fire_post_simulation_callback(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 1, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_post_integrate() {
    Diff::new(entry!(
        0x00d0_1440,
        callbacks::fire_post_integrate(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_post_collide_callback() {
    Diff::new(entry!(
        0x00d0_14f0,
        callbacks::fire_post_collide_callback(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_island_post_integrate() {
    Diff::new(entry!(
        0x00d0_15a0,
        callbacks::fire_island_post_integrate(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 3, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_island_post_collide_callback() {
    Diff::new(entry!(
        0x00d0_1650,
        callbacks::fire_island_post_collide_callback(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 3, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_impulse_limit_breached() {
    Diff::new(entry!(
        0x00d0_1700,
        callbacks::fire_contact_impulse_limit_breached(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 3, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_point_removed() {
    Diff::new(entry!(
        0x00d0_1900,
        callbacks::fire_contact_point_removed(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_process() {
    Diff::new(entry!(
        0x00d0_19b0,
        callbacks::fire_contact_process(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

#[test]
fn fire_contact_point_added() {
    Diff::new(entry!(
        0x00d0_1850,
        callbacks::fire_contact_point_added(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| scene(e, c.word(0), 2, 0))
    .goes_by_address(&[0x00d0_0370])
    .run()
    .assert_same();
}

// Profiling timestamps come from the system clock. Compare the deterministic
// records separately, keeping the stream full for the byte-for-byte runs.
#[test]
fn action_records_stop_at_capacity() {
    let mut e = Engine::new();
    let w = scene(&mut e, 1, 1, 36)[0];
    let stream = e.call(0x00fd_f044, &args![0u32]).u32();
    let buf = e.mem.u32(stream + 4);
    callbacks::fire_action_added(&mut e, Ptr::new(w), 42);
    assert_eq!(e.mem.u32(stream + 4), buf + 36);
    assert_eq!(e.mem.u32(buf), 0x010c_ca68);
    assert_eq!(e.mem.u32(buf + 12), 0x010c_41f8);
    assert_eq!(e.mem.u32(buf + 24), 0x010c_ca68);
    assert_eq!(e.mem.u32(buf + 36), 0);
}
