use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const SCRATCH_SIZE: u32 = 0x110;
fn rebuild_systems(e: &mut Engine, this: u32, node: u32, group: u32, frame: u32) -> bool {
    let nodes = frame + NODES;
    let kept = frame + KEPT;
    e.mem.set_u32(this + 0x14, group);
    open_list(e, nodes, NODES_VTABLE);
    e.call(COLLECT_NODES, &args![this, node, nodes]);
    open_list(e, kept, KEPT_VTABLE);
    let mut failed = false;
    let mut index = 0u32;
    while index < e.mem.u32(nodes + 8) {
        handle_node(e, this, frame, index, &mut failed);
        index += 1;
    }

    if e.mem.u32(this + 0xc) != 0 {
        let mut position = 0u32;
        loop {
            let slot = e.mem.u32(this + 8) + 4 * position;
            let kept_size = e.mem.u32(kept + 8);
            let mut still_wanted = false;
            let mut candidate = 0u32;
            if kept_size != 0 {
                loop {
                    let data = e.mem.u32(kept + 4);
                    if data != 0 && e.mem.u32(data + 4 * candidate) == e.mem.u32(slot) {
                        still_wanted = candidate != u32::MAX;
                        break;
                    }
                    candidate = candidate.wrapping_add(1);
                    if candidate >= kept_size {
                        break;
                    }
                }
            }
            if !still_wanted {
                let system = e.mem.u32(slot);
                if system != 0 {
                    discard_system(e, system);
                }
            }
            position += 1;
            if position >= e.mem.u32(this + 0xc) {
                break;
            }
        }
    }
    typed_call!(FAMILY,0x00ca_0e60, crate::havok::object_ops::bhkragdollpenetrationutil::copying_an_array_resizes_the_target_and_copies_the_words(e, Ptr::new(kept), Ptr::new(this + 4)));
    let count = e.mem.u32(this + 0xc);
    let has_systems = count > 0;
    let due = !has_systems && !failed;
    e.mem.set_u8(this + 0x18, u8::from(due));
    let mut reset = true;
    if due {
        let attempts = e.mem.u32(this + 0x1c).wrapping_add(1);
        e.mem.set_u32(this + 0x1c, attempts);
        if attempts <= 5 {
            reset = false;
        } else {
            e.mem.set_u8(this + 0x18, 0);
        }
    }
    if reset {
        e.mem.set_u32(this + 0x1c, 0);
    }
    if count != 0 {
        let mut system_index = 0u32;
        loop {
            let system = e.mem.u32(e.mem.u32(this + 8) + 4 * system_index);
            let skeleton = e.mem.u32(e.mem.u32(system + 4) + 0x2c);
            if e.mem.i32(skeleton + 0x1c) > 0 {
                let mut bone = 0u32;
                loop {
                    let system = e.mem.u32(e.mem.u32(this + 8) + 4 * system_index);
                    clear_penetration_mark(e, system, bone);
                    bone += 1;
                    let system = e.mem.u32(e.mem.u32(this + 8) + 4 * system_index);
                    let skeleton = e.mem.u32(e.mem.u32(system + 4) + 0x2c);
                    if (bone as i32) >= e.mem.i32(skeleton + 0x1c) {
                        break;
                    }
                }
            }
            system_index += 1;
            if system_index >= e.mem.u32(this + 0xc) {
                break;
            }
        }
    }
    close_list(e, kept, KEPT_VTABLE, true);
    close_list(e, nodes, NODES_VTABLE, false);
    has_systems
}
const COLLECT_NODES: u32 = 0x00ca_0f00;
const KEPT: u32 = 0x48;
const KEPT_VTABLE: u32 = 0x010c_7310;
const NODES: u32 = 0x58;
const NODES_VTABLE: u32 = 0x0107_1aec;
fn clear_penetration_mark(e: &mut Engine, system: u32, bone: u32) {
    let instance = e.mem.u32(system + 4);
    let map = e.mem.u32(instance + 0x20);
    let rigid_index = e.mem.i32(map + 4 * bone);
    if rigid_index < 0 {
        return;
    }
    let rigid_bodies = e.mem.u32(instance + 8);
    let body = e.mem.u32(rigid_bodies + 4 * rigid_index as u32);
    if body == 0 {
        return;
    }
    let shape = e.mem.u32(body + 0xc);
    if shape == 0 {
        return;
    }
    let owner = e.mem.u32(shape + 8);
    let filter = if owner != 0 && owner.wrapping_add(0x10) != 0 {
        e.mem.u32(owner.wrapping_add(0x10).wrapping_add(0x1c))
    } else {
        0
    };
    if (filter >> 14) & 1 == 0 {
        return;
    }
    let cleared = filter & 0xffff_bfff;
    if owner != 0 {
        e.call(NO_OP, &args![shape]);
        e.call(NO_OP, &args![shape]);
        let target = owner.wrapping_add(0x10);
        if target != 0 {
            e.mem.set_u32(target.wrapping_add(0x1c), cleared);
        }
    }
    e.vcall(shape, 0xc4, &args![]);
}
fn close_list(e: &mut Engine, list: u32, vtable: u32, clear: bool) {
    e.mem.set_u32(list, vtable);
    let data = e.mem.u32(list + 4);
    if data != 0 {
        let free = e.mem.u32(vtable + 8);
        e.call(free, &args![list, data]);
        if clear {
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 0xc, 0);
            e.mem.set_u32(list + 8, 0);
        }
    }
}
fn discard_system(e: &mut Engine, system: u32) {
    e.call(DESTROY_SYSTEM, &args![system]);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, system]);
}
fn handle_node(e: &mut Engine, this: u32, frame: u32, index: u32, failed: &mut bool) {
    let bodies = frame + BODIES;
    let parents = frame + PARENTS;
    open_frame_array(e, bodies);
    open_frame_array(e, parents);
    let nodes = e.mem.u32(frame + NODES + 4);
    let root = e.mem.u32(nodes + 4 * index);
    e.call(GATHER_BODIES, &args![this, root, bodies, parents]);
    if e.mem.u32(parents + 4) != 0 {
        let mut found = false;
        if e.mem.u32(this + 0xc) != 0 {
            let mut position = 0u32;
            loop {
                if found {
                    break;
                }
                let slot = e.mem.u32(this + 8) + 4 * position;
                let system = e.mem.u32(slot);
                if root == e.mem.u32(system) {
                    let instance = e.mem.u32(system + 4);
                    if e.mem.u32(bodies + 4) == e.mem.u32(instance + 0xc) {
                        let value = e.mem.u32(slot);
                        append_kept(e, frame + KEPT, value);
                        found = true;
                    }
                }
                position += 1;
                if position >= e.mem.u32(this + 0xc) {
                    break;
                }
            }
        }
        if !found {
            build_system(e, this, frame, index, failed);
        }
    }
    close_frame_array(e, parents);
    close_frame_array(e, bodies);
}
fn open_list(e: &mut Engine, list: u32, vtable: u32) {
    e.mem.set_u32(list, vtable);
    e.mem.set_u32(list + 4, 0);
    e.mem.set_u32(list + 8, 0);
    e.mem.set_u32(list + 0xc, 0);
}
const BODIES: u32 = 0x28;
const DESTROY_SYSTEM: u32 = 0x00ca_2020;
const GATHER_BODIES: u32 = 0x00ca_1f00;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NO_OP: u32 = 0x00a2_9680;
const PARENTS: u32 = 0x38;
fn append_kept(e: &mut Engine, list: u32, value: u32) {
    let size = e.mem.u32(list + 8);
    let capacity = e.mem.u32(list + 0xc);
    if size == capacity {
        if capacity == 0 {
            let data = e.vcall(list, 4, &args![4u32]).u32();
            e.mem.set_u32(list + 4, data);
            e.mem.set_u32(list + 0xc, 4);
        } else {
            let grown = if capacity > 0x400 {
                capacity.wrapping_add(0x400)
            } else {
                capacity.wrapping_mul(2)
            };
            e.call(ARRAY_REALLOC, &args![list, grown, size]);
            e.mem.set_u32(list + 0xc, grown);
        }
    }
    let size = e.mem.u32(list + 8).wrapping_add(1);
    e.mem.set_u32(list + 8, size);
    let data = e.mem.u32(list + 4);
    e.mem.set_u32(
        data.wrapping_add(4u32.wrapping_mul(size.wrapping_sub(1))),
        value,
    );
}
fn build_system(e: &mut Engine, this: u32, frame: u32, index: u32, failed: &mut bool) {
    let bodies = frame + BODIES;
    let parents = frame + PARENTS;
    let kept = frame + KEPT;
    let extras = frame + EXTRAS;
    open_list(e, extras, EXTRAS_VTABLE);
    e.call(COLLECT_EXTRAS, &args![this, bodies, extras]);
    let system = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x24u32])
        .u32();
    if system != 0 {
        for word in 0..7 {
            e.mem.set_u32(system + 4 * word, 0);
        }
        e.mem.set_u32(system + 0x1c, 0x8000_0000);
        e.mem.set_u8(system + 0x20, 1);
    }
    let reordered = e.call(REORDER_FOR_RAGDOLL, &args![bodies, parents]).i32();
    if reordered == 1 {
        *failed = true;
    } else {
        let nodes = e.mem.u32(frame + NODES + 4);
        let root = e.mem.u32(nodes + 4 * index);
        e.mem.set_u32(system, root);
        let skeleton = e
            .call(CREATE_SKELETON, &args![this, bodies, parents, extras])
            .u32();
        e.mem.set_u32(system + 8, skeleton);
        if skeleton != 0 {
            let instance = e
                .call(CREATE_RAGDOLL_INSTANCE, &args![skeleton, bodies, parents])
                .u32();
            e.mem.set_u32(system + 4, instance);
        }
        if e.mem.u32(system + 4) != 0 {
            attach_phantom_and_detector(e, this, frame, system);
        }
    }
    let complete = [0xc, 0, 0x10, 4, 8]
        .into_iter()
        .all(|offset| e.mem.u32(system + offset) != 0);
    if complete {
        let slot = e.call(ARRAY_APPEND, &args![kept]).u32();
        let data = e.mem.u32(kept + 4);
        e.mem.set_u32(data + 4 * slot, system);
    } else {
        discard_system(e, system);
    }
    close_list(e, extras, EXTRAS_VTABLE, true);
}
fn close_frame_array(e: &mut Engine, array: u32) {
    let start = e.mem.u32(array + 0xc);
    if start == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, start);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn open_frame_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let start = e.mem.u32(router);
    e.mem.set_u32(router, start.wrapping_add(0x100));
    e.mem.set_u32(array, start);
    e.mem.set_u32(array + 8, 0x8000_0040);
    e.mem.set_u32(array + 0xc, start);
}
const ARRAY_APPEND: u32 = 0x00b5_c360;
const ARRAY_REALLOC: u32 = 0x00cb_9ce0;
const COLLECT_EXTRAS: u32 = 0x00ca_1080;
const CREATE_RAGDOLL_INSTANCE: u32 = 0x00ce_a810;
const CREATE_SKELETON: u32 = 0x00ca_21c0;
const EXTRAS: u32 = 0x68;
const EXTRAS_VTABLE: u32 = 0x0104_e190;
const REORDER_FOR_RAGDOLL: u32 = 0x00ce_a030;
fn attach_phantom_and_detector(e: &mut Engine, this: u32, frame: u32, system: u32) {
    let bodies = frame + BODIES;
    let instance = e.mem.u32(system + 4);
    let first_list = e.mem.u32(instance + 8);
    let first_body = e.mem.u32(first_list);
    let owner = if first_body != 0 {
        e.mem.u32(first_body + 8)
    } else {
        0
    };
    let mut upper = splat(e.global::<f32>(UPPER_START));
    let mut lower = splat(e.global::<f32>(LOWER_START));
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(bodies + 4) {
        let body = e.mem.u32(e.mem.u32(bodies) + 4 * index);
        if e.mem.u32(body + 0x10) != 0 {
            let shape_owner = e.mem.u32(owner + 0x58);
            e.vcall(shape_owner, 0x3c, &args![body + 0x24, frame + BOUNDS]);
            let box_lower = load_vec(e, frame + BOUNDS);
            let box_upper = load_vec(e, frame + BOUNDS + 0x10);
            upper = zip_with(upper, box_upper, maxps);
            lower = zip_with(lower, box_lower, minps);
        }
        index += 1;
    }
    store_vec(e, frame + BOUNDS, lower);
    store_vec(e, frame + BOUNDS + 0x10, upper);
    let info = frame + PHANTOM_INFO;
    e.mem.set_u32(info + 0xc, 0);
    e.mem.set_u32(info + 0x10, 0);
    e.mem.set_u32(info + 0x14, 0x8000_0000);
    e.mem.set_u32(info + 4, 0);
    e.mem.set_u8(info + 8, 2);
    let group = e.mem.u32(this + 0x14);
    e.mem.set_u32(info, (group << 16) | 0x1e);
    store_vec(e, info + 0x20, lower);
    store_vec(e, info + 0x30, upper);
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    let phantom = if block != 0 {
        e.call(PHANTOM_CONSTRUCT, &args![block, info]).u32()
    } else {
        0
    };
    e.mem.set_u32(system + 0xc, phantom);
    let first_list = e.mem.u32(e.mem.u32(system + 4) + 8);
    let first_body = e.mem.u32(first_list);
    if first_body != 0 && e.mem.u32(first_body + 8) != 0 {
        let wrapper = e.mem.u32(first_body + 8);
        let world = e.mem.u32(wrapper + 0x350);
        if phantom != 0 {
            e.vcall(phantom, 0x9c, &args![world]);
        }
    }
    let skeleton = e.mem.u32(e.mem.u32(system + 4) + 0x2c);
    let phantom = e.mem.u32(system + 0xc);
    let detector_info = frame + DETECTOR_INFO;
    e.mem.set_u32(detector_info, skeleton);
    e.mem.set_u32(detector_info + 4, this);
    let phantom_word = e.mem.u32(phantom + 8);
    e.mem.set_u32(detector_info + 8, phantom_word);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let detector_block = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(detector_block + 4, 0x28);
    let detector = typed_call!(FAMILY,0x00d1_fa50, crate::havok::object_ops::support_92_copies_the_source_and_fills_the_array_with_ones::copies_the_source_and_fills_the_array_with_ones(e, Ptr::new(detector_block), Ptr::new(detector_info))).addr();
    e.mem.set_u32(system + 0x10, detector);
    e.call(DETECTOR_RESET, &args![detector]);

    let seconds = x87_load32(e.global::<u32>(BUDGET_SECONDS));
    let milliseconds = e.global::<f64>(MILLISECONDS);
    let budget = store_float(rounded(seconds * milliseconds));
    let now = e.call(GET_TIMER, &args![]).u64();
    e.mem.set_u32(
        this + 0x20,
        u32::from_le_bytes(now.to_le_bytes()[..4].try_into().unwrap()),
    );
    e.mem.set_u32(this + 0x24, (now >> 32) as u32);

    let scale = x87_m32(e.global::<u32>(TICK_SCALE));
    let ticks = e
        .call(FLOAT_TO_INT64, &args![rounded(x87_load32(budget) * scale)])
        .u64();
    e.mem.set_u32(
        this + 0x28,
        u32::from_le_bytes(ticks.to_le_bytes()[..4].try_into().unwrap()),
    );
    e.mem.set_u32(this + 0x2c, (ticks >> 32) as u32);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(info + 0x14);
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(info + 0x10, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(info + 0xc);

        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(8);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const BOUNDS: u32 = 0xe4;
const BUDGET_SECONDS: u32 = 0x0126_82b4;
const DETECTOR_INFO: u32 = 0x78;
const DETECTOR_RESET: u32 = 0x00d1_fa20;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const GET_TIMER: u32 = 0x00aa_4d80;
const LOWER_START: u32 = 0x0104_da48;
const MILLISECONDS: u32 = 0x0101_7b70;
const PHANTOM_CONSTRUCT: u32 = 0x0056_e550;
const PHANTOM_INFO: u32 = 0x94;
const TICK_SCALE: u32 = 0x011a_c39c;
const UPPER_START: u32 = 0x0104_e148;
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

// Typed from 00ca2ad0
pub fn without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(
    e: &mut Engine,
    this: u32,
    node: u32,
    group: u32,
) -> bool {
    e.with_stack(SCRATCH_SIZE, |e, scratch| {
        rebuild_systems(e, this, node, group, scratch.addr())
    })
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
