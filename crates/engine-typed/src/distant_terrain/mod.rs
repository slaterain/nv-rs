//! Distant terrain, object and tree LOD, and the tasks that load them.
//!
//! The main thread updates the terrain and IO task threads run the load tasks ([`Threads::Both`]).
//! Floating-point math follows the original x87 operations and stores, using the running
//! thread's precision.

use crate::{game_update, scene};
use engine_core::typed::{leaf, Family, FamilyId, Threads};
use engine_core::{args, typed_call, AbiFn, Engine, Ptr};

use self::calls::{MODEL_LOADER_QUEUE_TEXTURE, STREAM_ROOT, TASK_PRIORITY};
use self::layout::{
    SimpleArray, HEAP_CONTEXT_GUARD_SIZE, HEAP_SCOPE_MODE, MODEL_LOADER, SLOT_FORM_NAME, WORD_SIZE,
};

pub mod calls;
pub mod layout;
pub mod object_block;
pub mod runs;
pub mod terrain_chunk;
pub mod terrain_manager;
pub mod terrain_node;
pub mod tree_block;

pub const FAMILY: FamilyId = FamilyId::new(54);

pub static DISTANT_TERRAIN: Family = Family {
    name: "distant_terrain",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = object_block::funcs();
    all.extend(tree_block::funcs());
    all.extend(terrain_node::funcs());
    all.extend(terrain_chunk::funcs());
    all.extend(terrain_manager::funcs());
    all.extend(runs::funcs());
    all
}

/// Runs `body` in the heap context selected by a terrain load or update routine.
pub fn with_heap_context<R>(
    e: &mut Engine,
    context: u32,
    source_file: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(HEAP_CONTEXT_GUARD_SIZE, |e, guard| {
        with_heap_context_at(e, guard, context, source_file, line, body)
    })
}

fn with_heap_context_at<R>(
    e: &mut Engine,
    guard: Ptr,
    context: u32,
    source_file: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    typed_call!(
        scene::FAMILY,
        0x0040_4eb0,
        scene::helpers::scope_enter(e, guard, context, HEAP_SCOPE_MODE, source_file, line)
    );
    let value = body(e);
    typed_call!(
        scene::FAMILY,
        0x0040_4ee0,
        scene::helpers::scope_leave(e, guard)
    );
    value
}

fn held(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn delete_terrain_allocation<T>(e: &mut Engine, object: Ptr<T>) {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, object.cast())
    );
}

fn assign_scene_pointer(e: &mut Engine, slot: Ptr, object: u32) -> Ptr {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, slot, Ptr::new(object))
    )
}

pub(crate) fn coordinate_from_word(word: u32) -> i16 {
    crate::crt::low_half(word) as i16
}

fn read_world_name(e: &mut Engine, world: u32) -> u32 {
    e.vcall(world, SLOT_FORM_NAME, &[]).u32()
}

fn world_names(e: &mut Engine, world: u32) -> (u32, u32) {
    let file = read_world_name(e, world);
    let directory = read_world_name(e, world);
    (file, directory)
}

fn init_update_data(e: &mut Engine, buffer: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, buffer, 0.0, 0, 0)
    );
}

fn call_loaded_list(e: &mut Engine, callee: u32, list: u32, value: u32) {
    e.with_stack(WORD_SIZE, |e, item| {
        e.mem.set_u32(item.addr(), value);
        e.call(callee, &args![list, item]);
    });
}

fn stream_object(e: &mut Engine, stream: Ptr, index: u32) -> u32 {
    e.call(STREAM_ROOT, &args![stream, index]).u32()
}

fn queue_texture(e: &mut Engine, task: Ptr, buffer: Ptr) {
    let priority = e.call(TASK_PRIORITY, &args![task]).u32();
    let loader: u32 = e.global(MODEL_LOADER);
    e.call(
        MODEL_LOADER_QUEUE_TEXTURE,
        &args![loader, buffer, priority, task],
    );
}

fn array_len(e: &mut Engine, array: Ptr<SimpleArray>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

fn array_slot(e: &mut Engine, array: Ptr<SimpleArray>, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    )
}
