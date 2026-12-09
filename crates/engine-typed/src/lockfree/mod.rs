//! The lock-free map family (T4 of the migration plan, stage 1): the game's `LockFreeMap` (Xbox PDB),
//! its per-thread interfaces, its iterators and its counted-pointer holder. The model, texture, lip
//! sync, pathing and cell loaders keep their tasks in these maps, and every frame walks them; the task
//! manager keeps its own in a map with 64-bit keys ([`task_map`]).
//!
//! Stage 1: the objects stay in guest memory where the game made them, and are read through their
//! [`layout`]. Each function stays registered at its exe address, so the translations, the vtables
//! and the callback words reach the typed version unchanged; calls between functions of the family
//! are `typed_call!`s, Rust calls while the family is on.
//!
//! What a call by address in the translation did that the typed version does in its own body (the
//! iterator's flag tests, the marked-pointer helpers, the interface's release of its node slots)
//! is in each function's comment. The lock at +0x20 stays the game's own (`0040fbf0`, which yields
//! to the other game threads).
//!
//! Integers only, so the family's row is [`Threads::Both`]: nothing here depends on the control word.

use engine_core::ptr::{Field, Ptr};
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};
use layout::{
    BucketHead, HashListNode, Holder, InterfaceManager, LockFreeMap, LockFreeMapIterator,
    LockFreeQueue, MapInterface, NodeSlot, QueueInterface, QueueNode,
};

pub mod holder;
pub mod iface;
pub mod instances;
pub mod layout;
pub mod library;
pub mod manager;
pub mod map;
pub mod node;
pub mod queue;
pub(crate) mod store;
pub mod string_map;
pub mod task_map;

/// The memory-context scope the family's allocating functions run in (`thiscall(scope, context,
/// mode, source file, line)` .. `thiscall(scope)`), a 4-byte local: the context for the allocations,
/// named by the source of the thread-safe structures and a line.
pub(crate) const SCOPE_BEGIN: u32 = 0x0040_4eb0;
pub(crate) const SCOPE_END: u32 = 0x0040_4ee0;
pub(crate) const SCOPE_CONTEXT: u32 = 6;
pub(crate) const SCOPE_MODE: u32 = 1;
pub(crate) const SOURCE_FILE: u32 = 0x0101_73f8;
/// `operator new` and `operator delete` (`cdecl`).
pub(crate) const OPERATOR_NEW: u32 = 0x0040_1000;
pub(crate) const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The vector constructor iterator (`stdcall(block, element size, count, constructor)`).
pub(crate) const VECTOR_CONSTRUCT: u32 = 0x0040_1050;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(1);

/// `NV_TYPED=lockfree`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `lockfree:off`). Stage 2 (the pilot, `store.rs`): `lockfree:dual` mirrors
/// the maps' body in the slab and compares every access; `lockfree:moved` (K1) and `lockfree:freed` (K2) move it there.
pub static LOCKFREE: Family = Family {
    name: "lockfree",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: true,
    funcs,
};

/// The address of a field: what the game passes on where it hands a field to a function by
/// pointer (a count to an interlocked increment, a lock to its entry).
#[inline(always)]
pub(crate) fn field_ptr<S, T>(p: Ptr<S>, f: Field<S, T>) -> Ptr<T> {
    p.byte_add(f.off).cast()
}

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006e_c970,
            map::iterator_new(Ptr<LockFreeMapIterator>) -> Ptr<LockFreeMapIterator>
        ),
        entry!(
            0x006e_bde0,
            map::iterator_at_end(Ptr<LockFreeMapIterator>) -> bool
        ),
        entry!(0x0092_c820, holder::assign(Ptr<Holder>, Ptr<Holder>) -> Ptr),
        entry!(
            0x0044_d5c0,
            manager::interface_for_thread(Ptr<InterfaceManager>, Ptr<LockFreeMap>) -> Ptr
        ),
        entry!(
            0x0044_e3a0,
            manager::make_interface(Ptr<InterfaceManager>, Ptr<LockFreeMap>) -> Ptr
        ),
        entry!(
            0x0044_e550,
            iface::first_in_bucket(Ptr<MapInterface>, u32, Ptr<u32>, Ptr<Holder>) -> bool
        ),
        entry!(
            0x0052_9030,
            iface::search(Ptr<MapInterface>, u32, u32) -> u32
        ),
        entry!(
            0x0052_92a0,
            iface::retire(Ptr<MapInterface>, Ptr<HashListNode>)
        ),
        entry!(
            0x0044_e680,
            iface::next_in_bucket(Ptr<MapInterface>, u32, Ptr<u32>, Ptr<Holder>) -> bool
        ),
        entry!(
            0x0052_8ce0,
            iface::remove_from_bucket(Ptr<MapInterface>, u32, u32) -> bool
        ),
        entry!(0x0052_8bb0, iface::remove(Ptr<MapInterface>, u32) -> bool),
        entry!(
            0x0044_ea60,
            iface::first_word_in_bucket(Ptr<MapInterface>, u32, Ptr<u32>, Ptr<u32>) -> bool
        ),
        entry!(
            0x0044_eb80,
            iface::next_word_in_bucket(Ptr<MapInterface>, u32, Ptr<u32>, Ptr<u32>) -> bool
        ),
        entry!(
            0x0044_e820,
            iface::find_value(Ptr<MapInterface>, u32, Ptr<u32>) -> bool
        ),
        entry!(
            0x0044_c8e0,
            iface::find(Ptr<MapInterface>, u32, Ptr<Holder>) -> u8
        ),
        entry!(
            0x0044_c000,
            iface::insert(Ptr<MapInterface>, u32, u32, u8) -> u32
        ),
        entry!(
            0x0044_bd60,
            map::find(Ptr<LockFreeMap>, u32, Ptr<Holder>) -> u8
        ),
        entry!(0x0052_8b60, map::add(Ptr<LockFreeMap>, u32, u32, u8) -> u8),
        entry!(0x0090_62e0, map::remove(Ptr<LockFreeMap>, u32) -> u8),
        entry!(
            0x0044_d070,
            iface::insert_in_bucket(Ptr<MapInterface>, u32, u32, Ptr<Holder>, u8) -> bool
        ),
        entry!(
            0x0044_d240,
            iface::insert_word_in_bucket(Ptr<MapInterface>, u32, u32, Ptr<u32>, u8) -> bool
        ),
        entry!(
            0x0044_b8d0,
            map::iterate(
                Ptr<LockFreeMap>,
                Ptr<LockFreeMapIterator>,
                Ptr<u32>,
                Ptr<Holder>,
                u8,
            ) -> bool
        ),
        entry!(
            0x0044_c640,
            map::iterate_words(
                Ptr<LockFreeMap>,
                Ptr<LockFreeMapIterator>,
                Ptr<u32>,
                Ptr<u32>,
                u8,
            ) -> bool
        ),
        entry!(0x0044_c480, map::clear(Ptr<LockFreeMap>, u8)),
        entry!(
            0x0044_b750,
            map::construct(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_ba10,
            map::construct_anim_idle_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_bbe0,
            map::construct_replacement_kf_list_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_be80,
            map::construct_helmet_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_c040,
            map::construct_model_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_c270,
            map::construct_kf_model_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_c760,
            map::construct_texture_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_c920,
            map::construct_loaded_file_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0052_89e0,
            map::construct_cell_task_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0066_5cb0,
            map::construct_tree_node_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x006e_c660,
            map::construct_pathing_task_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0090_6160,
            map::construct_lip_task_map(Ptr<LockFreeMap>, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x0044_b660,
            queue::allocate_interface(Ptr<LockFreeQueue>, u32) -> u32
        ),
        entry!(0x0044_f220, iface::scan_deleted(Ptr<MapInterface>)),
        entry!(0x0044_c3f0, map::destroy(Ptr<LockFreeMap>)),
        entry!(
            0x0066_62a0,
            iface::search_string_map(Ptr<MapInterface>, u32, u32) -> u32
        ),
        entry!(
            0x0066_6080,
            iface::remove_from_bucket_string_map(Ptr<MapInterface>, u32, u32) -> bool
        ),
        entry!(
            0x0044_9530,
            map::find_word(Ptr<LockFreeMap>, u32, Ptr<u32>) -> u8
        ),
        entry!(
            0x0090_6570,
            map::iterate_lip_task_map(
                Ptr<LockFreeMap>,
                Ptr<LockFreeMapIterator>,
                Ptr<u32>,
                Ptr<u32>,
                u8,
            ) -> bool
        ),
        entry!(
            0x0044_f070,
            iface::scan_deleted_releasing(Ptr<MapInterface>)
        ),
        entry!(0x0044_c1e0, map::destroy_model_map(Ptr<LockFreeMap>)),
        entry!(0x0044_cae0, map::destroy_loaded_file_map(Ptr<LockFreeMap>)),
        entry!(0x0066_61e0, map::destroy_tree_node_map(Ptr<LockFreeMap>)),
        entry!(
            0x0066_61b0,
            map::delete_tree_node_map(Ptr<LockFreeMap>, u32) -> Ptr<LockFreeMap>
        ),
        entry!(0x006e_c870, map::destroy_pathing_task_map(Ptr<LockFreeMap>)),
        entry!(
            0x0044_d8f0,
            map::destroy_queued_reference_map(Ptr<LockFreeMap>)
        ),
        entry!(0x0044_d9b0, map::destroy_anim_idle_map(Ptr<LockFreeMap>)),
        entry!(
            0x0044_da70,
            map::destroy_replacement_kf_list_map(Ptr<LockFreeMap>)
        ),
        entry!(0x0044_db30, map::destroy_helmet_map(Ptr<LockFreeMap>)),
        entry!(0x0044_dc50, map::destroy_texture_map(Ptr<LockFreeMap>)),
        entry!(0x0052_8be0, map::destroy_cell_task_map(Ptr<LockFreeMap>)),
        entry!(0x0090_64e0, map::destroy_lip_task_map(Ptr<LockFreeMap>)),
        entry!(0x0044_9f80, map::interface_of(Ptr<LockFreeMap>) -> Ptr),
        entry!(
            0x006c_73b0,
            manager::construct(Ptr<InterfaceManager>, u32) -> Ptr
        ),
        // Stage-1 additions for stage 2 (the untyped readers and writers of the maps' body).
        entry!(
            0x0044_d510,
            iface::find_in_bucket(Ptr<MapInterface>, u32, u32, Ptr<Holder>) -> u8
        ),
        entry!(
            0x006e_c9b0,
            iface::find_word_in_bucket(Ptr<MapInterface>, u32, u32, Ptr<u32>) -> u8
        ),
        entry!(
            0x006e_c830,
            iface::lookup_word(Ptr<MapInterface>, u32, Ptr<u32>) -> u8
        ),
        entry!(
            0x0044_a130,
            iface::insert_word(Ptr<MapInterface>, u32, Ptr<u32>, u8) -> u8
        ),
        entry!(
            0x0066_5f20,
            iface::remove_string_map(Ptr<MapInterface>, u32) -> bool
        ),
        entry!(
            0x0066_6510,
            iface::retire_other(Ptr<MapInterface>, Ptr<HashListNode>)
        ),
        entry!(
            0x0044_d3f0,
            iface::remove_value_in_bucket(Ptr<MapInterface>, u32, Ptr<u32>) -> bool
        ),
        entry!(
            0x0044_df40,
            node::construct(Ptr<HashListNode>, u32, Ptr<Holder>) -> Ptr
        ),
        entry!(
            0x006e_cbd0,
            node::construct_word(Ptr<HashListNode>, u32, Ptr<u32>) -> Ptr
        ),
        entry!(0x0044_dd40, node::destroy(Ptr<HashListNode>)),
        entry!(0x0044_ed50, node::delete(Ptr<HashListNode>, u32) -> Ptr),
        entry!(
            0x0044_dde0,
            node::delete_plain(Ptr<LockFreeMap>, Ptr<HashListNode>)
        ),
        entry!(
            0x0044_edd0,
            node::delete_counted(Ptr<LockFreeMap>, Ptr<HashListNode>)
        ),
        entry!(
            0x0044_d000,
            iface::construct(
                Ptr<MapInterface>,
                Ptr<LockFreeMap>,
                Ptr<NodeSlot>,
                Ptr<NodeSlot>,
                Ptr<NodeSlot>,
            ) -> Ptr
        ),
        entry!(0x0090_6400, iface::allocate(Ptr<LockFreeMap>, u32) -> Ptr),
        entry!(
            0x0066_5e30,
            iface::allocate_tree(Ptr<LockFreeMap>, u32) -> Ptr
        ),
        entry!(0x0044_f200, iface::flush(Ptr<MapInterface>)),
        entry!(0x0044_ed80, iface::delete(Ptr<MapInterface>, u32) -> Ptr),
        entry!(0x0066_65c0, manager::destroy(Ptr<InterfaceManager>)),
        entry!(
            0x0066_6570,
            manager::delete(Ptr<InterfaceManager>, u32) -> Ptr
        ),
        entry!(0x0066_65a0, node::clear_marked_pointer(Ptr)),
        entry!(
            0x0090_6af0,
            iface::first_in_bucket_copy(Ptr<MapInterface>, u32, Ptr<u32>, Ptr<Holder>) -> bool
        ),
        entry!(
            0x0090_6c10,
            iface::next_in_bucket_copy(Ptr<MapInterface>, u32, Ptr<u32>, Ptr<Holder>) -> bool
        ),
        entry!(
            0x0090_6820,
            iface::find_counted_value(Ptr<MapInterface>, u32, Ptr<Holder>) -> bool
        ),
        entry!(
            0x0090_66d0,
            iface::remove_counted_value_in_bucket(Ptr<MapInterface>, u32, Ptr<Holder>) -> bool
        ),
        entry!(0x0044_f420, iface::flush_counted(Ptr<MapInterface>)),
        entry!(
            0x0052_93c0,
            iface::delete_counted(Ptr<MapInterface>, u32) -> Ptr
        ),
        entry!(0x0052_9330, manager::destroy_counted(Ptr<InterfaceManager>)),
        entry!(
            0x0052_9300,
            manager::delete_counted(Ptr<InterfaceManager>, u32) -> Ptr
        ),
        entry!(0x0052_8e40, map::clear_counted(Ptr<LockFreeMap>, u8)),
        entry!(0x0044_91f0, map::count(Ptr<LockFreeMap>) -> u32),
        entry!(
            0x0044_9580,
            map::add_word(Ptr<LockFreeMap>, u32, u32, u8) -> u8
        ),
        entry!(0x0044_95d0, map::remove_string(Ptr<LockFreeMap>, u32) -> u8),
        entry!(
            0x0044_9700,
            map::remove_value(Ptr<LockFreeMap>, u32, u32) -> u8
        ),
        entry!(
            0x0044_98b0,
            map::find_word_unlocked(Ptr<LockFreeMap>, u32, u32) -> u8
        ),
        entry!(0x0044_9210, queue::push_at(u32, u32, u32)),
        entry!(0x0044_9240, queue::push(Ptr<LockFreeQueue>, u32)),
        entry!(0x0044_9280, queue::pop(Ptr<LockFreeQueue>, u32) -> u8),
        entry!(0x0044_91c0, node::compare_and_swap(Ptr, u32, u32) -> bool),
        entry!(0x0044_92f0, string_map::copy_key(u32, u32) -> u32),
        entry!(
            0x0044_93d0,
            string_map::find_lowercase(Ptr<LockFreeMap>, u32, u32) -> u8
        ),
        entry!(
            0x0044_9460,
            string_map::add_lowercase(Ptr<LockFreeMap>, u32, u32, u8) -> u8
        ),
        entry!(
            0x0044_97f0,
            string_map::remove_lowercase(Ptr<LockFreeMap>, u32) -> u8
        ),
        entry!(0x0044_9500, string_map::copy_key_into(u32, u32, u32)),
        entry!(0x0044_96d0, string_map::key_not_below(u32, u32, u32) -> bool),
        entry!(0x0044_9880, string_map::keys_equal(u32, u32, u32) -> bool),
        entry!(0x0044_9750, string_map::hash(u32, u32) -> u32),
        entry!(0x0044_98e0, string_map::model_iterator_new(u32) -> u32),
        entry!(0x0044_9920, string_map::clear_key(u32)),
        entry!(0x0044_9960, string_map::kf_iterator_new(u32) -> u32),
        entry!(
            0x0044_92c0,
            instances::model_map_new(u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x0044_96a0,
            instances::kf_model_map_new(u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x0044_97c0,
            instances::loaded_file_map_new(u32, u32, u32, u32) -> u32
        ),
        entry!(0x0044_9940, instances::model_iterator_drop(u32)),
        entry!(0x0044_99a0, instances::kf_iterator_drop(u32)),
        entry!(0x0044_99c0, instances::reference_iterator_drop(u32)),
        entry!(0x0044_99e0, instances::anim_idle_iterator_drop(u32)),
        entry!(0x0044_9a00, instances::map_18_iterator_drop(u32)),
        entry!(0x0044_9a50, instances::model_map_delete(u32, u32) -> u32),
        entry!(0x0044_9a80, instances::kf_model_map_delete(u32, u32) -> u32),
        entry!(0x0044_9ab0, instances::loaded_file_map_delete(u32, u32) -> u32),
        entry!(
            0x0044_9ae0,
            instances::model_key_iterator_delete(u32, u32) -> u32
        ),
        entry!(0x0044_9b10, instances::model_iterator_delete(u32, u32) -> u32),
        entry!(0x0044_9b40, instances::kf_key_iterator_delete(u32, u32) -> u32),
        entry!(0x0044_9b70, instances::kf_iterator_delete(u32, u32) -> u32),
        entry!(
            0x0044_9ba0,
            instances::reference_iterator_delete(u32, u32) -> u32
        ),
        entry!(
            0x0044_9bd0,
            instances::anim_idle_iterator_delete(u32, u32) -> u32
        ),
        // The map's, nodes', managers' and queues' small members, and the helpers placed among them.
        entry!(0x0044_bdb0, map::offer(Ptr<LockFreeMap>, u32) -> u8),
        entry!(
            0x0044_c1c0,
            map::key_not_below(Ptr<LockFreeMap>, u32, u32) -> bool
        ),
        entry!(0x0044_caa0, map::bucket_of(Ptr<LockFreeMap>, u32) -> u32),
        entry!(0x0044_cac0, map::copy_key(Ptr<LockFreeMap>, u32, Ptr<u32>)),
        entry!(
            0x0044_ee20,
            map::bucket_head(Ptr<LockFreeMap>, u32) -> Ptr<BucketHead>
        ),
        entry!(
            0x0044_dec0,
            node::marked_node(Ptr<BucketHead>) -> Ptr<HashListNode>
        ),
        entry!(
            0x0044_df00,
            node::marked_node_again(Ptr<BucketHead>) -> Ptr<HashListNode>
        ),
        entry!(0x0044_df20, node::is_deleted(Ptr<HashListNode>) -> bool),
        entry!(0x0044_dff0, node::is_marked(Ptr<BucketHead>) -> bool),
        entry!(0x0044_e010, node::set_mark(Ptr<BucketHead>, bool)),
        entry!(0x0044_d5b0, manager::tls_get_value(u32) -> u32),
        entry!(0x0044_e330, manager::tls_alloc() -> u32),
        entry!(0x0044_e340, manager::tls_set_value(u32, u32) -> u32),
        entry!(0x0044_e360, manager::tls_free(u32) -> u32),
        entry!(
            0x0044_ee40,
            manager::destroy_queue_manager(Ptr<InterfaceManager>)
        ),
        entry!(
            0x0044_ed20,
            manager::delete_queue_manager(Ptr<InterfaceManager>, u32) -> Ptr<InterfaceManager>
        ),
        entry!(
            0x0044_e370,
            holder::copy_pointer(Ptr<Holder>, Ptr<Holder>) -> Ptr<Holder>
        ),
        entry!(
            0x0044_cd00,
            queue::construct_interface(
                Ptr<QueueInterface>,
                Ptr<LockFreeQueue>,
                Ptr<NodeSlot>,
                Ptr<NodeSlot>,
            ) -> Ptr<QueueInterface>
        ),
        entry!(
            0x0044_dfc0,
            queue::construct_node(Ptr<QueueNode>) -> Ptr<QueueNode>
        ),
        entry!(
            0x0044_e4f0,
            queue::retire(Ptr<QueueInterface>, Ptr<QueueNode>)
        ),
        entry!(0x0044_eed0, queue::scan_retired(Ptr<QueueInterface>)),
        entry!(0x0044_f3e0, queue::thread_count(Ptr<LockFreeQueue>) -> u32),
        entry!(0x0044_f400, queue::destroy_interface(Ptr<QueueInterface>)),
        entry!(
            0x0044_f3b0,
            queue::delete_interface(Ptr<QueueInterface>, u32) -> Ptr<QueueInterface>
        ),
        entry!(0x0044_e170, queue::clear(Ptr<LockFreeQueue>, bool)),
        entry!(
            0x0044_ccd0,
            library::traits_copy_s(u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x0044_d580,
            library::traits_move_s(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0044_d600, library::copy_range(u32, u32, u32) -> u32),
        entry!(0x0044_d670, library::allocate_words(u32) -> u32),
        entry!(0x0044_d6c0, library::bad_alloc_construct(Ptr, u32) -> Ptr),
        entry!(0x0044_d6f0, library::bad_alloc_destroy(Ptr)),
        entry!(0x0044_d710, library::bad_alloc_delete(Ptr, u32) -> Ptr),
        entry!(0x0044_e050, library::uncount_item(Ptr, Ptr) -> bool),
        entry!(0x0044_e0d0, library::item_key(Ptr) -> u64),
        entry!(0x0044_e0f0, library::write_words(Ptr, u32, u32) -> u32),
        entry!(
            0x0044_e120,
            library::stream_write(Ptr, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x0044_e420,
            library::copy_s_tagged(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0044_e440, library::copy_s(u32, u32, u32, u32) -> u32),
        entry!(
            0x0044_e460,
            library::move_s_tagged(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0044_e480, library::move_s(u32, u32, u32, u32) -> u32),
        entry!(
            0x0044_e4a0,
            library::move_elements(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x0044_f440,
            library::construct_float_ini_setting(Ptr, u32, u32) -> Ptr
        ),
        // The task manager's map with 64-bit keys: its bucket search and the key compare it calls.
        entry!(
            0x00c4_16a0,
            task_map::search(Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x00c3_f6b0,
            task_map::key_not_below(Ptr, u32, u32, u32, u32) -> bool
        ),
    ]
}
