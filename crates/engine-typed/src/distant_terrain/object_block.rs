use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask};
use super::FAMILY;
use crate::{ai, dispatch, multibound, scene};

// Typed from 006f5800
pub fn block_scene_node(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, stinger: bool) -> u32 {
    let field = if stinger {
        BGSDistantObjectBlock::stinger
    } else {
        BGSDistantObjectBlock::scene_node
    };
    let slot = this.addr().wrapping_add(field.off);
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 006f5a70
/// Clears application culling on a scene object and its descendants.
pub fn show_subtree(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, object: u32) {
    if object != 0 {
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(object), 0)
        );
    }
    if e.vcall(object, 0x0c, &args![]).u32() == 0 {
        return;
    }
    let node = Ptr::new(e.vcall(object, 0x0c, &args![]).u32());
    let mut index = 0;
    while index
        < typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, node)
        )
    {
        let child = typed_call!(
            multibound::FAMILY,
            0x0045_bc00,
            multibound::getters::node_child(e, node, index)
        );
        typed_call!(FAMILY, 0x006f_5a70, show_subtree(e, this, child));
        index += 1;
    }
}

// Typed from 006f6070
pub fn high_priority(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) -> u8 {
    e.get(this, BGSDistantObjectBlock::high_priority)
}

// Typed from 006f6250
pub fn copy_loaded_node(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>, out: Ptr) -> u32 {
    let source = this.byte_add(BGSDistantObjectBlockLoadTask::scene_node.off);
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, out, source.cast())
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006f_5800,
            block_scene_node(Ptr<BGSDistantObjectBlock>, bool) -> u32
        ),
        entry!(0x006f_5a70, show_subtree(Ptr<BGSDistantObjectBlock>, u32)),
        entry!(0x006f_6070, high_priority(Ptr<BGSDistantObjectBlock>) -> u8),
        entry!(
            0x006f_6250,
            copy_loaded_node(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> u32
        ),
    ]
}
