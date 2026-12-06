use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{
    BGSDistantTreeBlock, SimpleArray, TreeGroup, TreeInstance, TreeType, TREE_ATLAS_TEXTURE,
    TREE_SHADER_TEXTURE, TREE_SHARED_ALPHA, TREE_SHARED_STENCIL, TREE_STATIC_DATA_LOADED,
    TREE_TYPES,
};
use super::FAMILY;
use crate::{dispatch, pathing, scene};

// Typed from 006f7a60
pub fn set_shader_texture(e: &mut Engine, texture: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(TREE_SHADER_TEXTURE), Ptr::new(texture))
    );
}

// Typed from 006f83f0
pub fn release_static_data(e: &mut Engine) {
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, TREE_TYPES)) {
        let item = typed_call!(
            pathing::FAMILY,
            0x006b_3120,
            pathing::smoother_pov::edge_vert_at(e, Ptr::new(TREE_TYPES), index)
        );
        let at = item.byte_add(TreeType::geometry.off);
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, at, Ptr::NULL)
        );
        index += 1;
    }
    for at in [TREE_SHARED_STENCIL, TREE_SHARED_ALPHA, TREE_ATLAS_TEXTURE] {
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(at), Ptr::NULL)
        );
    }
    typed_call!(FAMILY, 0x006f_7a60, set_shader_texture(e, 0));
    e.set_global(TREE_STATIC_DATA_LOADED, 0u8);
}

fn set_instance_hidden(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlock>,
    id: u32,
    hidden: u8,
) -> bool {
    e.with_stack(4, |e, result| {
        e.mem.set_u32(result.addr(), 0);
        let map = this.byte_add(BGSDistantTreeBlock::instances.off);
        let found = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, map.cast(), id, result.cast())
        );
        if found == 0 {
            return false;
        }
        let instance = Ptr::new(e.mem.u32(result.addr()));
        e.set(instance, TreeInstance::hidden, hidden);
        let group = e.get(instance, TreeInstance::group);
        let groups = this.addr().wrapping_add(BGSDistantTreeBlock::groups.off);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, groups, group)
        );
        let group = Ptr::new(e.mem.u32(slot));
        e.set(group, TreeGroup::shader_current, 0);
        true
    })
}

// Typed from 006f9230
pub fn hide_instance(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>, id: u32, queue: u8) {
    if !set_instance_hidden(e, this, id, 1) && queue != 0 {
        e.with_stack(4, |e, argument| {
            e.mem.set_u32(argument.addr(), id);
            let queue = this
                .addr()
                .wrapping_add(BGSDistantTreeBlock::trees_queued_to_hide.off);
            e.call(0x007c_b2e0, &args![queue, argument]);
        });
    }
}

// Typed from 006f92a0
pub fn show_instance(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>, id: u32) {
    set_instance_hidden(e, this, id, 0);
}

// Typed from 006f9c70
pub fn clear_tree_types(e: &mut Engine, this: Ptr<SimpleArray>, free: u8) {
    let data = e.get(this, SimpleArray::data);
    if data == 0 {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    e.call(0x006f_a090, &args![this, data, size]);
    if free != 0 {
        typed_call!(
            pathing::FAMILY,
            0x006a_8500,
            pathing::search::free_data(e, this)
        );
        e.set(this, SimpleArray::data, 0);
        e.set(this, SimpleArray::capacity, 0);
    }
    e.set(this, SimpleArray::size, 0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_7a60, set_shader_texture(u32)),
        entry!(0x006f_83f0, release_static_data()),
        entry!(
            0x006f_9230,
            hide_instance(Ptr<BGSDistantTreeBlock>, u32, u8)
        ),
        entry!(0x006f_92a0, show_instance(Ptr<BGSDistantTreeBlock>, u32)),
        entry!(0x006f_9c70, clear_tree_types(Ptr<SimpleArray>, u8)),
    ]
}
