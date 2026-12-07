//! The crash and leak fixes of the texture list (`BSTexturePalette`, [`super`]).
//!
//! Written from the exe's own palette code (FalloutNV.exe 1.4.0.525, `00a61670`, `00a61890`,
//! `00a61a60`, `00a61cd0`, `00a61f30`, `0043c4c0`) and a play log of the stop it causes.

use super::Part;
use engine::prelude::*;
use engine::units::nimain::bstexturepalette::{
    bs_tex_map_remove_with_its_entries, fn_00a61a60_locked, BSEntryMap, BSTexMap,
};
pub use engine::units::nimain::bstexturepalette::{ENTRY_MAP_FIND, TEX_MAP_REMOVE};

/// A purged texture's entry left behind by the file-entry index.
///
/// The texture list keeps each texture in a slot of its size class and, beside it, an index from
/// a file entry to the slot. Two slots can carry one file entry (one file loaded once by its file
/// entry and once by its name). Removing a slot (the purge, `RemoveTexture`) takes the index's
/// first entry for the file entry (`00a61670`), which can be the other slot's, and the removed
/// slot is freed with its own entry still in the index; the next load of that file by its file
/// entry (`0043c4c0`, a queued texture) takes the destroyed texture, and the game frees it again
/// when the load is done. With the part, `BSTexMap::Remove` (`00a61890`, which frees every slot
/// that leaves the list while the index is in use) first drops any entry still on the slot it
/// frees (`bs_tex_map_remove_with_its_entries`).
pub const TEXTURE_ENTRIES: Part = Part {
    name: "texture list stale entries",
    env: "NV_CRASH_FIX_TEXTURE_ENTRIES",
    addresses: &[TEX_MAP_REMOVE],
    summary: "a texture dropped from the texture list after a loading screen no longer leaves a lookup pointing at it, so it is no longer freed twice (the game stopped after the loading screen)",
    install: install_texture_entries,
};

fn install_texture_entries(e: &mut Engine) {
    let (at, f) = entry!(
        0x00a6_1890,
        bs_tex_map_remove_with_its_entries(Ptr<BSTexMap>, u32)
    );
    debug_assert_eq!(at, TEX_MAP_REMOVE);
    e.register(at, f);
}

/// A texture found by its file entry while a purge frees it.
///
/// The lookup by file entry (`0043c4c0`, from `QueuedTexture::Run` and
/// `ModelLoader::QueueTexture_ov2`, through `00a61a60`) takes no lock, while the purge removes,
/// under the texture list's lock, each texture only the list holds. A loading thread can read a
/// slot, the purge on another thread then frees the slot and its texture, and the loading thread
/// takes a reference on the destroyed texture and frees it again when its load is done. With the
/// part the lookup and its reference are made under the list's lock (`fn_00a61a60_locked`), so a
/// texture a lookup found counts that reference before any purge can test it.
pub const TEXTURE_LOOKUPS: Part = Part {
    name: "texture lookups locked",
    env: "NV_CRASH_FIX_TEXTURE_LOOKUPS",
    addresses: &[ENTRY_MAP_FIND],
    summary: "a loading thread that finds a texture in the texture list while the game drops unused textures no longer takes one that is being destroyed (the game could stop after a loading screen)",
    install: install_texture_lookups,
};

fn install_texture_lookups(e: &mut Engine) {
    let (at, f) = entry!(
        0x00a6_1a60,
        fn_00a61a60_locked(Ptr<BSEntryMap>, u32, u32, u32) -> bool
    );
    debug_assert_eq!(at, ENTRY_MAP_FIND);
    e.register(at, f);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// The palette's globals: the entry map's pointer, and its spin lock (owner at +0, count at
    /// +4).
    const ENTRY_MAP: u32 = 0x011f_4468;
    const ADD_CRIT: u32 = 0x011f_4480;
    /// The callees outside the palette, doubled here: the spin lock's entry, the reference count's
    /// two imports, `tolower`, the texture path's key offset and the memory manager's free.
    const SPIN_LOCK_ENTER: u32 = 0x0040_fbf0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const TOLOWER: u32 = 0x00ec_67aa;
    const FIND_TEXTURE_PATH_OFFSET: u32 = 0x00af_4170;
    const DEALLOCATE: u32 = 0x00aa_4060;
    /// The exe's own `BSEntryMap::Remove` and key hash, called by their addresses.
    const ENTRY_MAP_REMOVE: u32 = 0x00a6_1670;
    const KEY_TO_HASH_INDEX: u32 = 0x00a6_1530;
    /// The test textures' virtual table (`DeleteThis` in slot 1, the name's holder in slot
    /// 0x9c) and the doubles it names.
    const TEXTURE_VTABLE: u32 = 0x0300_0000;
    const DOUBLE_DELETE: u32 = 0x0700_0001;
    const DOUBLE_NAME: u32 = 0x0700_0004;
    /// The file entry the test's slots carry, and its bucket in the entry map.
    const FILE_ENTRY: u32 = 0x100;
    const ENTRY_BUCKET: u32 = (FILE_ENTRY >> 4) % 0x3e9;

    /// A texture list built by hand in a test engine with `part` installed or not: one size class
    /// and the entry map, the callees outside the list doubled, and what the doubles saw.
    struct Palette {
        e: Engine,
        tex_map: u32,
        entry_map: u32,
        /// The blocks given back to the memory manager, in order.
        freed: Rc<RefCell<Vec<u32>>>,
        /// The textures destroyed.
        deleted: Rc<RefCell<Vec<u32>>>,
        /// Each reference taken: the count's address, and the lock's owner and count then.
        referenced: Rc<RefCell<Vec<(u32, u32, u32)>>>,
    }

    impl Palette {
        fn new(part: &Part, fixed: bool) -> Palette {
            let mut e = Engine::new();
            if fixed {
                (part.install)(&mut e);
            }
            e.map(ENTRY_MAP & !0xfff, 0x1000);
            let mut slots = vec![0u32; 0x28];
            slots[1] = DOUBLE_DELETE;
            slots[0x9c / 4] = DOUBLE_NAME;
            e.put_vtable(TEXTURE_VTABLE, &slots);
            let deleted = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&deleted);
            e.register_double(DOUBLE_DELETE, move |_, a| {
                log.borrow_mut().push(a[0]);
                Ret::default()
            });
            e.register(DOUBLE_NAME, |_, a| (a[0] + 0x10).into_ret());
            e.register(TOLOWER, |_, a| (a[0] as u8).to_ascii_lowercase().into_ret());
            // The test's names are keys whole.
            e.register(FIND_TEXTURE_PATH_OFFSET, |_, _| 0u32.into_ret());
            let freed = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&freed);
            e.register_double(DEALLOCATE, move |_, a| {
                log.borrow_mut().push(a[1]);
                Ret::default()
            });
            e.register(SPIN_LOCK_ENTER, |e, a| {
                assert_eq!(a, &[ADD_CRIT, 0]);
                e.mem.set_u32(ADD_CRIT, 1);
                let count = e.mem.u32(ADD_CRIT + 4);
                e.mem.set_u32(ADD_CRIT + 4, count + 1);
                Ret::default()
            });
            let referenced = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&referenced);
            e.register_double(INTERLOCKED_INCREMENT, move |e, a| {
                log.borrow_mut()
                    .push((a[0], e.mem.u32(ADD_CRIT), e.mem.u32(ADD_CRIT + 4)));
                let count = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]) - 1;
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            let tex_map = e.mem.alloc(0xb28);
            let entry_map = e.mem.alloc(0xfa8);
            e.mem.set_u32(ENTRY_MAP, entry_map);
            Palette {
                e,
                tex_map,
                entry_map,
                freed,
                deleted,
                referenced,
            }
        }

        /// A slot of the size class holding a new texture named `name` (the list's reference
        /// only) under [`FILE_ENTRY`], with its entry in the entry map: the slot and the entry.
        fn slot(&mut self, name: &str) -> (u32, u32) {
            let e = &mut self.e;
            let text = e.mem.alloc(name.len() as u32 + 1);
            e.mem.set_cstr(text, name.as_bytes());
            let texture = e.mem.alloc(0x20);
            e.mem.set_u32(texture, TEXTURE_VTABLE);
            e.mem.set_u32(texture + 4, 1);
            e.mem.set_u32(texture + 0x10, text);
            let slot = e.mem.alloc(0x10);
            let bucket = self.tex_map + e.call(KEY_TO_HASH_INDEX, &args![text]).u32() * 4;
            e.mem.set_u32(slot, texture);
            e.mem.set_u32(slot + 4, FILE_ENTRY);
            e.mem.set_u32(slot + 8, e.mem.u32(bucket));
            e.mem.set_u32(bucket, slot);
            let count = e.mem.u32(self.tex_map + 0xb24);
            e.mem.set_u32(self.tex_map + 0xb24, count + 1);
            let entry = e.mem.alloc(8);
            let bucket = self.entry_map + ENTRY_BUCKET * 4;
            e.mem.set_u32(entry, slot);
            e.mem.set_u32(entry + 4, e.mem.u32(bucket));
            e.mem.set_u32(bucket, entry);
            let count = e.mem.u32(self.entry_map + 0xfa4);
            e.mem.set_u32(self.entry_map + 0xfa4, count + 1);
            (slot, entry)
        }

        fn texture(&self, slot: u32) -> u32 {
            self.e.mem.u32(slot)
        }
    }

    /// Two slots with one file entry, the older removed as the purge and `RemoveTexture` remove
    /// it: the exe's `BSEntryMap::Remove` by file entry, which takes the first entry, the newer
    /// slot's, then `BSTexMap::Remove` by its address. The list, the two slots and entries.
    fn remove_one_of_two_slots_with_one_file_entry(fixed: bool) -> (Palette, [(u32, u32); 2]) {
        let mut p = Palette::new(&TEXTURE_ENTRIES, fixed);
        let older = p.slot("first.dds");
        let newer = p.slot("second.dds");
        let removed = p.e.call(ENTRY_MAP_REMOVE, &args![p.entry_map, FILE_ENTRY]);
        assert_eq!(
            removed.u32(),
            newer.0,
            "the first entry is the newer slot's"
        );
        assert_eq!(*p.freed.borrow(), [newer.1]);
        p.e.call(TEX_MAP_REMOVE, &args![p.tex_map, older.0]);
        assert_eq!(*p.deleted.borrow(), [p.texture(older.0)]);
        assert_eq!(p.e.mem.u32(p.tex_map + 0xb24), 1);
        (p, [older, newer])
    }

    #[test]
    fn a_removed_slot_takes_its_entry_with_it() {
        let (p, [(older, older_entry), (newer, newer_entry)]) =
            remove_one_of_two_slots_with_one_file_entry(true);
        let bucket = p.entry_map + ENTRY_BUCKET * 4;
        assert_eq!(p.e.mem.u32(bucket), 0, "no entry points at the freed slot");
        assert_eq!(p.e.mem.u32(p.entry_map + 0xfa4), 0);
        assert_eq!(*p.freed.borrow(), [newer_entry, older_entry, older]);
        assert_eq!(p.e.mem.u32(newer + 4), 0);
    }

    /// The exe: the freed slot's entry stays, for the next lookup by file entry to find.
    #[test]
    fn without_the_part_the_removed_slots_entry_stays() {
        let (p, [(older, older_entry), (_, newer_entry)]) =
            remove_one_of_two_slots_with_one_file_entry(false);
        let bucket = p.entry_map + ENTRY_BUCKET * 4;
        assert_eq!(p.e.mem.u32(bucket), older_entry);
        assert_eq!(
            p.e.mem.u32(older_entry),
            older,
            "the entry is the freed slot's"
        );
        assert_eq!(p.e.mem.u32(p.entry_map + 0xfa4), 1);
        assert_eq!(*p.freed.borrow(), [newer_entry, older]);
    }

    /// The lookup by file entry, called by its address: the texture found and its reference, and
    /// the lock's owner and count while the reference was taken.
    fn lookup(fixed: bool) -> (u32, u32, u32, u32) {
        let mut p = Palette::new(&TEXTURE_LOOKUPS, fixed);
        let (slot, _) = p.slot("wall.dds");
        let out = p.e.mem.alloc(4);
        let found =
            p.e.call(
                ENTRY_MAP_FIND,
                &args![p.entry_map, ENTRY_BUCKET, FILE_ENTRY, out],
            )
            .bool();
        assert!(found);
        let texture = p.texture(slot);
        assert_eq!(p.e.mem.u32(out), texture);
        assert_eq!(p.e.mem.u32(ADD_CRIT + 4), 0, "the lock is left");
        let referenced = p.referenced.borrow().clone();
        assert_eq!(referenced.len(), 1);
        let (count, owner, depth) = referenced[0];
        assert_eq!(count, texture + 4);
        (p.e.mem.u32(count), owner, depth, p.e.mem.u32(ADD_CRIT))
    }

    #[test]
    fn the_lookup_takes_its_reference_under_the_lists_lock() {
        assert_eq!(lookup(true), (2, 1, 1, 0));
    }

    /// The exe: the reference is taken with the lock free.
    #[test]
    fn without_the_part_the_lookup_takes_no_lock() {
        assert_eq!(lookup(false), (2, 0, 0, 0));
    }
}
