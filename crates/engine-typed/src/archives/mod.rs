//! The archives family: the archive manager's question "which listed archive owns this file
//! entry?", asked for every file the game opens from a BSA (models, textures, terrain chunks,
//! sounds). The answer comes from a walk over every listed archive and, in each, over every
//! directory's block of 16-byte file entries until one holds the entry's address. On the
//! crowded Goodsprings street that walk made about 16,000 calls by address a frame on main
//! (`NV_CALL_COUNT`, 2026-11-23): one per directory asked.
//!
//! - [`lookup`]: the walk (`00af6910`), an archive's test of its directories (`00afdc00`) and a
//!   directory's test of its file entries (`00afdbc0`).
//! - [`files`]: `BSFile`, the buffered file stream (construct, read, write, seek, close).
//! - [`finder`]: the file finder (`GetFile`, the search-path walk, file lists, path hashes).
//! - [`search_paths`]: search paths and lists, the file cache, the system file's members and the
//!   archive record byte swaps.
//! - [`tasklets`]: the tasklet manager's task groups and hooks.
//!
//! Reached: `00af6910` by address from the two `GetFileIndex` virtuals (`0043bfe0`, `006fc440`),
//! the model loader and the distant terrain chunks, and from `00af6340` (`GetFile`'s step);
//! `00afdc00` from the walk only (the typed walk calls it directly); `00afdbc0` from `00afdc00`
//! only. Each stays registered at its exe address.
//!
//! Stage 1: the archives stay in guest memory where the game made them. **Integers only**, so the
//! row is [`Threads::Both`].

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod archive_object;
pub mod extension;
pub mod file_list;
pub mod file_queries;
pub mod files;
pub mod find;
pub mod find_file;
pub mod finder;
pub mod invalidation;
pub mod lookup;
pub mod opening;
pub mod paths;
pub mod registry;
pub mod search_paths;
pub mod settings;
pub mod tables;
pub mod tasklets;

/// This family's bit: what each `typed_call!` of it names (32, the first id of the widened flag
/// word; the ids below it are taken or held).
pub const FAMILY: FamilyId = FamilyId::new(32);

/// `NV_TYPED=archives`. A plain native conversion proved by its differential tests (real archive
/// directory tables included), so on unless `NV_TYPED` says otherwise.
pub static ARCHIVES: Family = Family {
    name: "archives",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![
        entry!(0x00af_dbc0, lookup::directory_holds(u32, u32) -> bool),
        entry!(0x00af_dc00, lookup::archive_holds(Ptr, u32) -> bool),
        entry!(0x00af_6910, lookup::owner_of(Ptr, u32) -> u32),
        entry!(0x00af_4170, paths::texture_path_offset(Ptr, bool) -> u32),
        entry!(0x00af_4200, paths::data_relative_path(Ptr, Ptr, u32) -> bool),
        entry!(0x00af_4250, paths::model_path(Ptr, Ptr, u32)),
        entry!(0x00af_4310, paths::without_data(Ptr, Ptr, u32)),
        entry!(0x00af_4390, settings::profiling() -> bool),
        entry!(0x00af_43a0, settings::set_archive_settings(u8, Ptr, Ptr, u32)),
        entry!(0x00af_4460, settings::set_collision_checks(u8)),
        entry!(0x00af_4470, settings::set_three_words(u32, u32, u32)),
        entry!(0x00af_4490, settings::set_invalidation(u8, Ptr)),
        entry!(0x00af_44f0, settings::free_strings()),
        entry!(0x00af_4540, settings::default_buffer_size()),
        entry!(0x00af_4550, opening::open_master_archives() -> bool),
        entry!(0x00af_4be0, opening::open_archive(Ptr, u16, u8) -> u32),
        entry!(0x00af_5320, registry::find_by_name(Ptr) -> u32),
        entry!(0x00af_5480, registry::add(u32)),
        entry!(0x00af_5550, registry::remove(u32) -> bool),
        entry!(0x00af_56d0, registry::remove_if_listed(u32) -> bool),
        entry!(0x00af_5700, registry::remove_by_name(u32) -> bool),
        entry!(0x00af_5820, registry::shut_down()),
        entry!(0x00af_59e0, registry::cleanup_strings_after_startup()),
        entry!(0x00af_59f0, registry::build_name_tables()),
        entry!(0x00af_5ab0, invalidation::read_file(Ptr)),
        entry!(0x00af_5e40, invalidation::invalidate_file(u32) -> bool),
        entry!(0x00af_5fa0, find_file::get_file(Ptr, u32, u32) -> u32),
        entry!(0x00af_6160, find_file::archive_of(Ptr, u32) -> u32),
        entry!(0x00af_6320, find_file::has_file(Ptr, u32) -> bool),
        entry!(0x00af_6340, find_file::file_of_entry(u32, Ptr, u32, u32) -> u32),
        entry!(0x00af_6430, find_file::entry_in_slot(u32, u32, u32, u32) -> u32),
        entry!(0x00af_6540, find_file::entry_of_type(u8, u32, u32, u32) -> u32),
        entry!(0x00af_6690, file_queries::first_file_entry(u32, u32, u32, u32) -> u32),
        entry!(0x00af_67d0, file_queries::entry_name(u32, u32, u32) -> bool),
        entry!(0x00af_6ba0, file_list::add_to_file_list(u32, Ptr, Ptr, u32)),
        entry!(0x00af_6e50, file_list::sort_hashes(Ptr, i32, i32)),
        entry!(0x00af_7060, file_list::add_archive_files(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00af_7400, file_queries::random_file_in_directory(u32, u32, u32) -> bool),
        entry!(0x00af_7800, file_queries::smallest_file_in_directory(u32, u32, u32) -> bool),
        entry!(0x00af_7c40, file_queries::each_archive_per_file(u32, u32, u32)),
        entry!(0x00af_7d80, extension::type_of_name(Ptr) -> u32),
        entry!(0x00af_7db0, extension::type_of_extension(Ptr) -> u32),
        entry!(0x00af_7e80, file_queries::name_has_hash(u32, u32) -> bool),
        entry!(0x00af_7eb0, archive_object::construct(Ptr, Ptr, u32, u8, u8) -> Ptr),
        entry!(0x00af_8e60, tables::destroy(Ptr)),
        entry!(0x00af_8f10, tables::build_file_names(Ptr)),
        entry!(0x00af_9230, tables::free_directory_names(Ptr)),
        entry!(0x00af_92f0, tables::free_file_names(Ptr, bool)),
        entry!(0x00af_9410, tables::free_directories(Ptr)),
        entry!(0x00af_94c0, tables::directory_name(Ptr, u32) -> u32),
        entry!(0x00af_96d0, tables::file_name(Ptr, u32, u32) -> u32),
        entry!(0x00af_9ad0, find::directory_of(Ptr, u32) -> u32),
        entry!(0x00af_9b60, find::file_of(Ptr, u32, u32) -> u32),
        entry!(0x00af_9ba0, find::name_of(Ptr, u32) -> u32),
        entry!(0x00af_9bf0, find::find(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00af_9c50, find::find_directory(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00af_a120, find::find_file(Ptr, u32, Ptr, Ptr, Ptr, bool) -> bool),
        entry!(0x00af_a6e0, find::find_entry(Ptr, Ptr, Ptr, Ptr) -> u32),
    ];
    all.extend(files::funcs());
    all.extend(finder::funcs());
    all.extend(search_paths::funcs());
    all.extend(tasklets::funcs());
    all
}
