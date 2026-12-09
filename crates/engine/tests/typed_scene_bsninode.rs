//! The differential test of the `BSNiNode` natives (`engine_typed::scene::bsninode`) against their
//! translations. The world: nodes with their child arrays and vtables, a parent, controllers,
//! properties and extra data. What stands in: every callee the natives reach, registered here, so
//! each function's own logic is compared alone.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::scene::bsninode;
use engine_typed::culling::layout::NiNode;

/// Stand-ins: vtable slots and callees.
const SLOT_REPARENT: u32 = 0x7200_0000;
const SLOT_DETACH: u32 = 0x7200_0001;
const SLOT_ATTACH: u32 = 0x7200_0002;
const SLOT_SET_TARGET: u32 = 0x7200_0003;
const SLOT_IS_NODE: u32 = 0x7200_0004;
const SLOT_IS_GEOMETRY: u32 = 0x7200_0005;
const SLOT_CLONE_AFTER: u32 = 0x7200_0006;
const SLOT_DELETE: u32 = 0x7200_0007;
const SLOT_GET_RTTI: u32 = 0x7200_0008;

const VT_THIS: u32 = 0x7100_0000;
const VT_CHILD: u32 = 0x7100_1000;
const VT_PARENT: u32 = 0x7100_2000;
const VT_MANAGER: u32 = 0x7100_3000;
const VT_CONTROLLER: u32 = 0x7100_4000;
const VT_DETACHED: u32 = 0x7100_5000;

/// The `NiControllerManager` RTTI block (checked by value, never read).
const NI_CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
/// Two RTTI chains in mapped memory: the manager's reaches `NiControllerManager`; the other's ends.
const MANAGER_RTTI: u32 = 0x7300_0000;
const PLAIN_RTTI: u32 = 0x7300_0100;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A block of `size` bytes with `words` written at its start.
fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *word);
    }
    at
}

/// An object of `size` bytes whose vtable is at `vtable`.
fn object(e: &mut Engine, size: u32, vtable: u32) -> u32 {
    let at = block(e, size, &[]);
    e.mem.set_u32(at, vtable);
    at
}

/// A vtable of `slots` words, every unused slot 0.
fn vtable(e: &mut Engine, at: u32, size: u32, slots: &[(u32, u32)]) {
    let mut table = vec![0u32; (size / 4) as usize];
    for (slot, target) in slots {
        table[(slot / 4) as usize] = *target;
    }
    e.put_vtable(at, &table);
}

/// A node of 0xac bytes whose child array holds `children` (its size word is their count).
fn node(e: &mut Engine, vtable: u32, children: &[u32]) -> u32 {
    let at = object(e, 0xac, vtable);
    let base = block(e, 4 * (children.len() as u32).max(1), children);
    e.mem.set_u32(at + 0xa0, base);
    e.mem.set_u16(at + 0xa4, children.len() as u16);
    e.mem.set_u16(at + 0xa6, children.len() as u16);
    at
}

#[test]
fn bsninode_construct() {
    Diff::new(entry!(0x00c5_f570, bsninode::construct(Ptr<NiNode>) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_ecb0, |_, a| ret(a[0]));
            vec![block(e, 0xac, &[])]
        })
        .goes_by_address(&[0x00a5_ecb0])
        .run()
        .assert_same();
}

#[test]
fn bsninode_reparent_skin_instances() {
    Diff::new(entry!(
        0x00c5_f5a0,
        bsninode::reparent_skin_instances(Ptr<NiNode>, Ptr, Ptr)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        vtable(
            e,
            VT_THIS,
            0x120,
            &[(0x100, SLOT_REPARENT)],
        );
        vtable(
            e,
            VT_CHILD,
            0x40,
            &[(0x0c, SLOT_IS_NODE), (0x18, SLOT_IS_GEOMETRY)],
        );
        e.register(SLOT_IS_NODE, |e, a| {
            if e.mem.u32(a[0] + 0x40) != 0 {
                ret(a[0])
            } else {
                ret(0)
            }
        });
        e.register(SLOT_IS_GEOMETRY, |_, a| ret(a[0]));
        e.register(SLOT_REPARENT, |_, _| Ret::default());
        let this = object(e, 0xac, VT_THIS);
        // A skinned geometry, a bare one, a child node, and an empty slot.
        let skinned = object(e, 0xc0, VT_CHILD);
        let skin = block(e, 0x14, &[]);
        e.mem.set_u32(skinned + 0xbc, skin);
        let bare = object(e, 0xc0, VT_CHILD);
        let child_node = object(e, 0xc0, VT_CHILD);
        e.mem.set_u32(child_node + 0x40, 1);
        let source = node(e, 0, &[skinned, 0, bare, child_node]);
        let root = if case.word(0) == 0 { 0 } else { 0x5555 };
        vec![this, source, root]
    })
    .run()
    .assert_same();
}

#[test]
fn bsninode_build_from_source() {
    // The variant: 0 takes apart without the check, 1 is animated by its controllers, 2 takes
    // apart after a failed billboard test, 3 is animated as a billboard.
    Diff::new(entry!(
        0x00c5_f680,
        bsninode::build_from_source(Ptr<NiNode>, Ptr, bool) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let variant = case.word(0);
        let check = variant >= 1;
        vtable(e, VT_PARENT, 0x120, &[(0xe4, SLOT_DETACH), (0xdc, SLOT_ATTACH)]);
        vtable(
            e,
            VT_MANAGER,
            0xa0,
            &[(0x08, SLOT_GET_RTTI), (0x98, SLOT_SET_TARGET)],
        );
        vtable(
            e,
            VT_CONTROLLER,
            0xa0,
            &[(0x08, SLOT_GET_RTTI), (0x98, SLOT_SET_TARGET)],
        );
        vtable(e, VT_DETACHED, 0x10, &[(0x04, SLOT_DELETE)]);
        e.map(MANAGER_RTTI, 0x1000);
        e.mem
            .set_u32(MANAGER_RTTI + 4, NI_CONTROLLER_MANAGER_RTTI);
        e.register(SLOT_GET_RTTI, |e, a| ret(e.mem.u32(a[0] + 0x40)));
        e.register(SLOT_DETACH, |e, a| {
            let detached = object(e, 8, VT_DETACHED);
            e.mem.set_u32(detached + 4, 1);
            e.mem.set_u32(a[2], detached);
            Ret::default()
        });
        e.register(SLOT_ATTACH, |_, _| Ret::default());
        e.register(SLOT_SET_TARGET, |_, _| Ret::default());
        e.register(SLOT_DELETE, |_, _| Ret::default());
        e.register(0x00a5_ecb0, |_, a| ret(a[0]));
        let billboard = variant == 3;
        e.register_double(0x0065_32c0, move |_, _| if billboard { ret(1) } else { ret(0) });
        e.register(0x00c5_fb80, |_, _| Ret::default());
        e.register(0x00a5_ed10, |_, _| Ret::default());
        e.register(0x00c5_f5a0, |_, _| Ret::default());
        e.register(0x00a5_e2d0, |_, _| Ret::default());
        e.register(0x00a6_d450, |_, _| Ret::default());
        e.register(0x0062_bc90, |_, _| Ret::default());
        e.register(0x0043_9410, |_, _| Ret::default());
        e.register(0x0065_4640, |e, a| {
            let list = a[0] + 0x24;
            let head = e.mem.u32(list);
            e.mem.set_u32(list, e.mem.u32(head));
            e.mem.set_u32(list + 8, e.mem.u32(list + 8) - 1);
            Ret::default()
        });
        e.register(0x00a5_bba0, |_, _| Ret::default());
        e.register(0x00a5_bca0, |_, _| Ret::default());
        e.register(0x00a5_bf50, |e, a| {
            let array = e.mem.u32(a[0] + 0x10);
            let count = e.mem.u16(a[0] + 0x14);
            for i in 1..u32::from(count) {
                e.mem.set_u32(array + 4 * (i - 1), e.mem.u32(array + 4 * i));
            }
            e.mem.set_u16(a[0] + 0x14, count - 1);
            ret(1)
        });
        e.register(0x00a5_b950, |_, _| Ret::default());
        e.register(0x00fd_f05c, |_, _| Ret::default());
        e.register(0x00fd_f100, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register(0x00ec_6cde, |_, a| {
            let mut at = 0;
            Ret {
                st0: f64::take(a, &mut at).abs(),
                ..Ret::default()
            }
        });

        let this = block(e, 0xac, &[]);
        let source = node(e, 0, &[]);
        // The parent.
        let parent = object(e, 0xac, VT_PARENT);
        e.mem.set_u32(source + 0x18, parent);
        // The name.
        let name = block(e, 8, &[]);
        e.mem.set_u32(source + 8, name);
        // Two controllers: a manager, then another (only in the variants that keep them).
        if variant == 0 || variant == 1 {
            let manager = object(e, 0x34, VT_MANAGER);
            e.mem.set_u32(manager + 0x40, MANAGER_RTTI);
            let controller = object(e, 0x34, VT_CONTROLLER);
            e.mem.set_u32(controller + 0x40, PLAIN_RTTI);
            e.mem.set_u32(manager + 0x30, controller);
            e.mem.set_u32(source + 0x0c, manager);
        }
        // The collision object.
        e.mem.set_u32(source + 0x1c, 0xc011);
        // Children: two of three slots used.
        let kid_a = block(e, 8, &[]);
        let kid_b = block(e, 8, &[]);
        let children = node(e, 0, &[kid_a, 0, kid_b]);
        e.mem.set_u32(source + 0xa0, e.mem.u32(children + 0xa0));
        e.mem.set_u16(source + 0xa6, 3);
        // Two properties in the source's list.
        let second = block(e, 0xc, &[0, 0, 0x9902]);
        let first = block(e, 0xc, &[second, 0, 0x9901]);
        e.mem.set_u32(source + 0x24, first);
        e.mem.set_u32(source + 0x28, second);
        e.mem.set_u32(source + 0x2c, 2);
        // A transform.
        for i in 0..13u32 {
            e.mem.set_f32(source + 0x34 + 4 * i, i as f32 + 0.5);
        }
        e.mem.set_f32(source + 0x64, -2.5);
        // Two extra data.
        let extras = block(e, 8, &[0xe001, 0xe002]);
        e.mem.set_u32(source + 0x10, extras);
        e.mem.set_u16(source + 0x14, 2);
        vec![this, source, u32::from(check)]
    })
    .goes_by_address(&[
        0x00a5_ecb0,
        0x0065_32c0,
        0x00c5_fb80,
        0x00a5_ed10,
        0x00c5_f5a0,
        0x00a5_e2d0,
        0x00ec_6cde,
    ])
    .local_at(SLOT_DETACH, 2, 4)
    .run()
    .assert_same();
}

#[test]
fn bsninode_destruct() {
    Diff::new(entry!(0x00c5_faa0, bsninode::destruct(Ptr<NiNode>)))
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register(0x00a5_e930, |_, _| Ret::default());
            vec![block(e, 0xac, &[])]
        })
        .goes_by_address(&[0x00a5_e930])
        .run()
        .assert_same();
}

#[test]
fn bsninode_create_clone() {
    Diff::new(entry!(
        0x00c5_fac0,
        bsninode::create_clone(Ptr<NiNode>, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 0x66])])
    .setup(|e, case| {
        vtable(e, VT_THIS, 0xc0, &[(0xbc, SLOT_CLONE_AFTER)]);
        e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
        e.register(0x00c5_f570, |e, a| {
            e.mem.set_u32(a[0], VT_THIS);
            ret(a[0])
        });
        e.register(0x00c5_fb60, |_, _| Ret::default());
        e.register(SLOT_CLONE_AFTER, |_, _| Ret::default());
        vec![block(e, 0xac, &[]), case.word(0)]
    })
    .goes_by_address(&[0x00aa_13e0, 0x00c5_f570, 0x00c5_fb60])
    .run()
    .assert_same();
}

#[test]
fn bsninode_copy_members() {
    Diff::new(entry!(
        0x00c5_fb60,
        bsninode::copy_members(Ptr<NiNode>, Ptr<NiNode>, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00a5_dc80, |_, _| Ret::default());
        vec![block(e, 0xac, &[]), block(e, 0xac, &[]), case.word(0)]
    })
    .goes_by_address(&[0x00a5_dc80])
    .run()
    .assert_same();
}

#[test]
fn bsninode_name_with_suffix() {
    Diff::new(entry!(0x00c5_fb80, bsninode::name_with_suffix(Ptr, u32)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00ec_6130, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
            e.register(0x00ec_65a6, |_, _| Ret::default());
            e.register(0x00ec_6bd2, |_, _| Ret::default());
            let object = block(e, 0x10, &[]);
            if case.word(0) != 0 {
                let name = block(e, 8, &[]);
                e.mem.set_u32(object + 8, name);
                e.mem.set_cstr(name, b"Node");
            }
            let suffix = block(e, 8, &[]);
            e.mem.set_cstr(suffix, b"Anim");
            vec![object, suffix]
        })
        .goes_by_address(&[0x00ec_6130, 0x00aa_3e40, 0x00ec_65a6, 0x00ec_6bd2])
        .run()
        .assert_same();
}

#[test]
fn bsninode_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00c5_fc20,
        bsninode::scalar_deleting_destructor(Ptr<NiNode>, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x101])])
    .setup(|e, case| {
        e.register(0x00c5_faa0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![block(e, 0xac, &[]), case.word(0)]
    })
    .goes_by_address(&[0x00c5_faa0, 0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn bsninode_get_rtti() {
    Diff::new(entry!(0x00c5_fc60, bsninode::get_rtti(Ptr<NiNode>) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            vec![block(e, 0xac, &[])]
        })
        .run()
        .assert_same();
}
