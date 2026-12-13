use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILD_TREE: u32 = 0x00d9_db30;
const LABEL_BUILD_SINGLE: u32 = 0x010c_d2a4;
fn new_tree(e: &mut Engine, cinfo: u32) -> u32 {
    let heap = router_field(e, 0x10);
    let block = e.vcall(heap, 4, &args![0x50u32]).u32();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x00d9_7970,
            crate::havok::link_ops::hkkdtree::hk_kd_tree_hk_kd_tree(
                e,
                Ptr::new(block),
                Ptr::new(cinfo)
            )
        )
        .addr()
    } else {
        0
    }
}
fn release_tree(e: &mut Engine, tree: u32) {
    if tree != 0 {
        typed_call!(
            FAMILY,
            0x00d9_7850,
            crate::havok::sdk::hkkdtree::hk_kd_tree_destructor(e, Ptr::new(tree))
        );
        let heap = router_field(e, 0x10);
        e.vcall(heap, 8, &args![tree, 0x50u32]);
    }
}
fn router_field(e: &mut Engine, offset: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + offset)
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn push_array_collidables(e: &mut Engine, islands: u32, array: u32) {
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(islands + 4) {
        let table = e.mem.u32(islands);
        let island = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        push_island_collidables(e, island, array, None);
        index = index.wrapping_add(1);
    }
}
fn push_back(e: &mut Engine, array: u32, value: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn push_island_collidables(e: &mut Engine, island: u32, array: u32, skip: Option<u32>) {
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(island + 0x4c) {
        let entities = e.mem.u32(island + 0x48);
        let entity = e.mem.u32(entities.wrapping_add(index.wrapping_mul(4)));
        if Some(entity) != skip {
            push_back(e, array, entity.wrapping_add(0x10));
        }
        index = index.wrapping_add(1);
    }
}
const LABEL_BUILD_DISTRIBUTED: u32 = 0x010c_d104;
const LABEL_FINISH: u32 = 0x010c_d0c4;
const LABEL_QUEUE: u32 = 0x010c_d0fc;
const LABEL_START: u32 = 0x010c_d0f4;
const LABEL_WAIT_FOR_COMPLETION: u32 = 0x010c_d0e0;
const LABEL_WAIT_SEMAPHORE: u32 = 0x010c_d0d0;
fn release_stack_block(e: &mut Engine, data: u32, capacity: u32) {
    let allocator = router_field(e, 0xc);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn stack_block(e: &mut Engine, cell: u32, bytes: i32) -> (u32, u32) {
    let allocator = router_field(e, 0xc);
    e.mem.set_i32(cell, bytes);
    let data = e.vcall(allocator, 0xc, &args![cell]).u32();
    let granted = e.mem.i32(cell) / 4;
    (
        data,
        if granted == 0 {
            NOT_OWNED
        } else {
            granted as u32
        },
    )
}
const NOT_OWNED: u32 = 0x8000_0000;
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_GATHER: u32 = 0x010c_d2cc;
const LABEL_REBUILD: u32 = 0x010c_d2c0;
const LABEL_UPDATE: u32 = 0x010c_d2d8;
// Typed from 00d0a560
pub fn build_tree_single_threaded(e: &mut Engine, this: Ptr, tree_slot: Ptr, collidables: Ptr) {
    let this = this.addr();
    let slot = tree_slot.addr();
    let collidables = collidables.addr();
    e.with_stack(0x70, |e, frame| {
        let base = frame.addr();
        let (buffers, mediator, cinfo) = (base + 0x1c, base + 0x24, base + 0x30);
        let world = e.mem.u32(this + 0x1c);
        typed_call!(FAMILY,0x00d9_df50, crate::havok::scene_ops::hkpcollidablemediator::hkp_collidable_mediator_ctor(e, Ptr::new(mediator), Ptr::new(collidables), Ptr::new(world)));
        let old = e.mem.u32(slot);
        release_tree(e, old);
        let count = typed_call!(FAMILY,0x00d9_e000, crate::havok::scalar::hkp_collidable_mediator_get_num_primitives(e, Ptr::new(mediator)));
        typed_call!(FAMILY,0x00d9_76d0, crate::havok::sdk::hkkdtree::hk_kd_tree_cinfo_hk_kd_tree_cinfo(e, Ptr::new(cinfo)));
        let world = e.mem.u32(this + 0x1c);
        let broad_phase = e.mem.u32(world + 0x58);
        e.vcall(broad_phase, 0x40, &args![cinfo + 0x10, cinfo + 0x20]);
        e.mem.set_u32(cinfo, count);
        e.mem.set_u8(cinfo + 5, 0);
        let tree = new_tree(e, cinfo);
        e.mem.set_u32(slot, tree);
        profile_record(e, LABEL_BUILD_SINGLE);
        typed_call!(FAMILY,0x00d9_d800, crate::havok::sdk::hkkdtreebuildingutils::hk_kd_tree_building_utils_allocate_buffers(e, Ptr::new(buffers), count as i32));
        let projected = e.mem.u32(buffers);
        typed_call!(FAMILY,0x00d9_dab0, crate::havok::dispatch_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_project_primitives(e, Ptr::new(mediator), 0u32 as i32, count as i32, Ptr::new(projected)));
        let tree = e.mem.u32(slot);
        e.call(BUILD_TREE, &args![buffers, tree]);
        typed_call!(FAMILY,0x00d9_d840, crate::havok::state_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_deallocate_buffers(e, Ptr::new(buffers), count as i32));
        profile_record(e, PROFILE_END);
    });
}

// Typed from 00d0a6a0
pub fn gather_collidables_from_world(e: &mut Engine, this: Ptr, array: Ptr) {
    let this = this.addr();
    let array = array.addr();
    e.mem.set_u32(array + 4, 0);
    let world = e.mem.u32(this + 0x1c);
    let broad_phase = e.mem.u32(world + 0x58);
    let wanted = e.vcall(broad_phase, 0x24, &args![]).u32() as i32;
    let heap = router_field(e, 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(heap), Ptr::new(array), target, 4u32 as i32)
        );
    }
    let world = e.mem.u32(this + 0x1c);
    push_array_collidables(e, world + 0x28, array);
    let world = e.mem.u32(this + 0x1c);
    push_array_collidables(e, world + 0x34, array);
    let world = e.mem.u32(this + 0x1c);
    let phantoms = world + 0x110;
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(phantoms + 4) {
        let table = e.mem.u32(phantoms);
        let item = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        let collidable = item.wrapping_add(0x10);
        if e.mem.u32(collidable) != 0 {
            push_back(e, array, collidable);
        }
        index = index.wrapping_add(1);
    }
    let world = e.mem.u32(this + 0x1c);
    let island = e.mem.u32(world + 0x20);
    let fixed = e.mem.u32(world + 0x24);
    push_island_collidables(e, island, array, Some(fixed));
}

// Typed from 00d0a810
pub fn runs_a_job_on_the_queue_and_waits(
    e: &mut Engine,
    this: Ptr,
    tree_slot: Ptr,
    collidables: Ptr,
    job_queue: Ptr,
    workers: Ptr,
) {
    let this = this.addr();
    let slot = tree_slot.addr();
    let collidables = collidables.addr();
    let queue = job_queue.addr();
    let workers = workers.addr();
    e.with_stack(0xd0, |e, frame| {
        let base = frame.addr();
        let (buffers, cinfo, job) = (base + 0x14, base + 0x40, base + 0x70);
        let old = e.mem.u32(slot);
        release_tree(e, old);
        let count = e.mem.u32(collidables + 4);
        typed_call!(FAMILY,0x00d9_76d0, crate::havok::sdk::hkkdtree::hk_kd_tree_cinfo_hk_kd_tree_cinfo(e, Ptr::new(cinfo)));
        let world = e.mem.u32(this + 0x1c);
        e.mem.set_u32(cinfo, count);
        e.mem.set_u8(cinfo + 5, 1);
        let broad_phase = e.mem.u32(world + 0x58);
        e.vcall(broad_phase, 0x40, &args![cinfo + 0x10, cinfo + 0x20]);
        let tree = new_tree(e, cinfo);
        e.mem.set_u32(slot, tree);
        typed_call!(FAMILY,0x00d9_d800, crate::havok::sdk::hkkdtreebuildingutils::hk_kd_tree_building_utils_allocate_buffers(e, Ptr::new(buffers), count as i32));
        let heap = router_field(e, 0x10);
        let block = e.vcall(heap, 4, &args![0x10u32]).u32();
        e.mem.set_u32(block, 4);
        let (first_data, first_capacity) = stack_block(e, base + 0x2c, 0x10);
        let (second_data, second_capacity) = stack_block(e, base + 0x28, 0x10);
        let heap = router_field(e, 0x10);
        let semaphore_block = e.vcall(heap, 4, &args![4u32]).u32();
        let semaphore = if semaphore_block != 0 {
            typed_call!(FAMILY,0x00d0_4350, crate::havok::sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(e, Ptr::new(semaphore_block), 0u32, 0x3e8u32)).addr()
        } else {
            0
        };
        let world = e.mem.u32(this + 0x1c);
        e.mem.set_u8(job, 6);
        e.mem.set_u8(job + 1, 3);
        e.mem.set_u8(job + 2, 1);
        e.mem.set_u16(job + 4, 0x60);
        e.mem.set_u16(job + 6, 0xffff);
        e.mem.set_u32(job + 0x10, semaphore);
        e.mem.set_u32(job + 0x14, block);
        let world_word = e.mem.u32(world + 0x78);
        e.mem.set_u32(job + 0x1c, world_word);
        let buffer_words = (e.mem.u32(buffers), e.mem.u32(buffers + 4));
        e.mem.set_u32(job + 0x20, buffer_words.0);
        e.mem.set_u32(job + 0x24, buffer_words.1);
        e.mem.set_u32(job + 0x30, first_data);
        e.mem.set_u32(job + 0x34, second_data);
        let data = e.mem.u32(collidables);
        e.mem.set_u32(job + 0x50, data);
        let tree = e.mem.u32(slot);
        let tree_words = (
            e.mem.u32(tree),
            e.mem.u32(tree + 0x1c),
            e.mem.u32(tree + 0x10),
            e.mem.u32(tree + 0x14),
            e.mem.u32(tree + 0x18),
        );
        e.mem.set_u32(job + 0x28, tree_words.0);
        e.mem.set_u32(job + 0x2c, tree_words.1);
        e.mem.set_u32(job + 0x38, tree_words.2);
        e.mem
            .set_u32(job + 0x3c, tree_words.4.wrapping_add(tree_words.3));
        e.mem.set_u32(job + 0x40, tree_words.4);
        profile_start_record(e, LABEL_BUILD_DISTRIBUTED, LABEL_QUEUE);
        typed_call!(FAMILY,0x00d0_4b50, crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job(e, Ptr::new(queue), Ptr::new(job), 0u32));
        profile_record(e, LABEL_START);
        e.vcall(workers, 0xc, &args![queue, 3u32]);
        typed_call!(FAMILY,0x00d0_51b0, crate::havok::link_ops::hkjobqueue::hk_job_queue_process_all_jobs(e, Ptr::new(queue)));
        profile_record(e, LABEL_WAIT_FOR_COMPLETION);
        e.vcall(workers, 0x10, &args![]);
        profile_record(e, LABEL_WAIT_SEMAPHORE);
        typed_call!(FAMILY,0x00d0_4380, crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(e, Ptr::new(semaphore)));
        profile_record(e, LABEL_FINISH);
        let (first, second) = (e.mem.u32(job + 0x30), e.mem.u32(job + 0x34));
        let tree = e.mem.u32(slot);
        typed_call!(FAMILY,0x00d9_d950, crate::havok::link_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_complete_distributed_build(e, Ptr::new(tree), count as i32, Ptr::new(first), Ptr::new(second)));
        profile_record(e, LABEL_END);
        typed_call!(FAMILY,0x00d9_d840, crate::havok::state_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_deallocate_buffers(e, Ptr::new(buffers), count as i32));
        let heap = router_field(e, 0x10);
        e.vcall(heap, 8, &args![block, 0x10u32]);
        if semaphore != 0 {
            typed_call!(FAMILY,0x00d0_4370, crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_destructor(e, Ptr::new(semaphore)));
            let heap = router_field(e, 0x10);
            e.vcall(heap, 8, &args![semaphore, 4u32]);
        }
        release_stack_block(e, second_data, second_capacity);
        release_stack_block(e, first_data, first_capacity);
    });
}

// Typed from 00d0ac40
pub fn picks_the_distributed_build_only_with_both_words(
    e: &mut Engine,
    this: Ptr,
    tree_slot: Ptr,
    collidables: Ptr,
    job_queue: Ptr,
    workers: Ptr,
) {
    if job_queue.addr() != 0 && workers.addr() != 0 {
        typed_call!(
            FAMILY,
            0x00d0_a810,
            crate::havok::numeric_ops::hkpkdtreeworldmanager::runs_a_job_on_the_queue_and_waits(
                e,
                this,
                tree_slot,
                collidables,
                job_queue,
                workers
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x00d0_a560,
            crate::havok::numeric_ops::hkpkdtreeworldmanager::build_tree_single_threaded(
                e,
                this,
                tree_slot,
                collidables
            )
        );
    }
}

// Typed from 00d0ac70
pub fn update_from_world(e: &mut Engine, this: Ptr, job_queue: Ptr, workers: Ptr) {
    profile_start_record(e, LABEL_UPDATE, LABEL_GATHER);
    e.with_stack(0xc, |e, array| {
        e.mem.set_u32(array.addr() + 8, NOT_OWNED);
        typed_call!(FAMILY,0x00d0_a6a0, crate::havok::numeric_ops::hkpkdtreeworldmanager::gather_collidables_from_world(e, this, array));
        profile_record(e, LABEL_REBUILD);
        let slot = Ptr::new(this.addr() + 0x10);
        typed_call!(FAMILY,0x00d0_ac40, crate::havok::numeric_ops::hkpkdtreeworldmanager::picks_the_distributed_build_only_with_both_words(e, this, slot, array, job_queue, workers));
        e.mem.set_u8(this.addr() + 0x20, 0);
        profile_record(e, LABEL_END);
        let heap = router_field(e, 0x10);
        let capacity = e.mem.u32(array.addr() + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array.addr());
            let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
            e.vcall(heap, 0x10, &args![data, bytes]);
        }
    });
}
