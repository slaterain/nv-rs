//! The mods' files seam in these tests (no platform layer here, which refuses the names that
//! leave the game's folder: `engine_platform::mod_files`' own tests): files of this test's thread
//! by lower-case name, and every name read, as the command gave it.

use engine_core::mod_files::{self as mf, Listed, ModFileCalls};
use engine_core::Engine;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static FILES: RefCell<BTreeMap<Vec<u8>, Vec<u8>>> = RefCell::default();
    static ASKED: RefCell<Vec<Vec<u8>>> = RefCell::default();
}

fn read(_: &Engine, name: &[u8]) -> Result<Vec<u8>, u32> {
    ASKED.with(|a| a.borrow_mut().push(name.to_vec()));
    FILES
        .with(|f| f.borrow().get(&name.to_ascii_lowercase()).cloned())
        .ok_or(mf::ERROR_FILE_NOT_FOUND)
}
fn exists(_: &Engine, _: &[u8]) -> bool {
    false
}
fn create_directory(_: &mut Engine, _: &[u8]) -> Result<(), u32> {
    Err(mf::ERROR_NOT_SUPPORTED)
}
fn write(_: &mut Engine, _: &[u8], _: &[u8]) -> Result<(), u32> {
    Err(mf::ERROR_NOT_SUPPORTED)
}
fn read_head(e: &Engine, name: &[u8], max: usize) -> Result<Vec<u8>, u32> {
    read(e, name).map(|mut bytes| {
        bytes.truncate(max);
        bytes
    })
}
fn list(_: &Engine, _: &[u8]) -> Vec<Listed> {
    Vec::new()
}
fn name_key(name: &[u8]) -> Vec<u16> {
    name.iter()
        .map(|b| u16::from(b.to_ascii_uppercase()))
        .collect()
}
static CALLS: ModFileCalls = ModFileCalls {
    read,
    exists,
    directory_exists: exists,
    create_directory,
    write,
    append: write,
    read_head,
    list,
    name_key,
};

/// Installs the calls (once a run) and empties this thread's files and names read.
pub fn fresh() {
    mf::install(&CALLS);
    FILES.with(|f| f.borrow_mut().clear());
    ASKED.with(|a| a.borrow_mut().clear());
}

/// The file `name` (any case) holds `bytes`.
pub fn put(name: &str, bytes: &[u8]) {
    FILES.with(|f| {
        f.borrow_mut()
            .insert(name.to_ascii_lowercase().into_bytes(), bytes.to_vec())
    });
}

/// The names read since [`fresh`], emptied.
pub fn asked() -> Vec<Vec<u8>> {
    ASKED.with(|a| std::mem::take(&mut *a.borrow_mut()))
}
