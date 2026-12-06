//! `BSTreeModel`.

use super::*;
use engine_typed::scene::tree_model;

const SPEED_TREE_DESTRUCT: u32 = 0x00b0_3b30;

#[test]
fn model_delete_speed_tree() {
    Diff::new(entry!(0x0066_6910, tree_model::delete_speed_tree(Ptr, u32) -> Ptr))
        .trees()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
        .setup(|e, case| {
            world(e);
            stand_in(e, SPEED_TREE_DESTRUCT, 1, |_, _| Ret::default());
            vec![dirty(e, 0xa0), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn model_is_instance() {
    Diff::new(entry!(0x0066_6f00, tree_model::is_instance(Ptr<_>) -> bool))
        .trees()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x102, 0x8000_0002])])
        .setup(|e, case| {
            world(e);
            let model = dirty(e, 0x50);
            e.mem.set_u32(model + 8, case.word(0));
            vec![model]
        })
        .run()
        .assert_same();
}

/// Four counted pointers, the second null, the third one's object on its last reference, behind a
/// count.
fn pointer_array(e: &mut Engine, count: u32) -> u32 {
    let block = dirty(e, 0x14);
    e.mem.set_u32(block, count);
    for (i, references) in [2, 0, 1, 3].into_iter().enumerate() {
        let object = if references == 0 {
            0
        } else {
            counted(e, references)
        };
        e.mem.set_u32(block + 4 + 4 * i as u32, object);
    }
    block + 4
}

#[test]
fn model_delete_pointer_array() {
    Diff::new(entry!(0x0066_7120, tree_model::delete_pointer_array(Ptr, u32) -> Ptr))
        .trees()
        .inputs(&[Input::Of(&[3, 0, 1, 2, 4]), Input::Of(&[4, 0, 1, 3])])
        .setup(|e, case| {
            world(e);
            vec![pointer_array(e, case.word(1)), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn model_construct_pointer() {
    Diff::new(entry!(0x0066_94e0, tree_model::construct_pointer(Ptr) -> Ptr))
        .trees()
        .setup(|e, _| {
            world(e);
            vec![dirty(e, 8)]
        })
        .run()
        .assert_same();
}

#[test]
fn model_create_alpha_property() {
    Diff::new(entry!(0x0066_98f0, tree_model::create_alpha_property() -> Ptr))
        .trees()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 0 {
                stand_in(e, 0x00aa_13e0, 1, |_, _| Ret::default());
            }
            stand_in(e, 0x0043_91c0, 1, |_, a| (a[0] + 0x40).into_ret());
            for setter in [0x0049_ed90, 0x0043_93c0, 0x0043_93e0, 0x0094_db80] {
                stand_in(e, setter, 2, |_, _| Ret::default());
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn model_rigid_body() {
    Diff::new(entry!(0x0066_a630, tree_model::rigid_body(Ptr<_>) -> u32))
        .trees()
        .inputs(&[Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            world(e);
            let model = dirty(e, 0x50);
            e.mem.set_u32(model + 0x38, case.word(0));
            vec![model]
        })
        .run()
        .assert_same();
}
