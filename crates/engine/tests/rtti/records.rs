//! RTTI records for a fixture's objects. `__RTDynamicCast` (`00ec43fb`) is the crt family's, so a
//! Diff that names that family runs the cast as itself on both sides, reading the records the exe's
//! compiler wrote: the complete object locator in the word before each vtable, the class hierarchy
//! it names and the type descriptors there (the layouts in `engine_typed::crt::rtti`). A fixture
//! whose code casts its objects gives them records here.
//!
//! A class here is one single-inheritance hierarchy: the types a cast finds, each at an offset from
//! the complete object, then the types a cast may come from. A cast of an object of the class (at
//! offset 0 of its complete object) from one of those to a type the class finds answers the object
//! plus that type's offset, so any address; every other cast answers null. A type descriptor's name
//! (`+8`) is its address in hex, so two types compare equal only at the same address.

use engine_core::prelude::*;

/// Where a fixture's records go.
pub struct Rtti {
    next: u32,
    end: u32,
}

impl Rtti {
    /// Records in the `len` bytes from `at`, mapped here.
    pub fn new(e: &mut Engine, at: u32, len: u32) -> Rtti {
        e.map(at, len);
        Rtti {
            next: at,
            end: at + len,
        }
    }

    fn take(&mut self, len: u32) -> u32 {
        let at = self.next;
        self.next += len;
        assert!(
            self.next <= self.end,
            "the RTTI records need more than the {:x} bytes up to {:08x}",
            len,
            self.end
        );
        at
    }

    /// Names each type descriptor (`.?AV`, its address in hex and `@@` at `+8`), mapping it: every
    /// type the code casts from or to, and every type a class lists.
    pub fn name_types(e: &mut Engine, types: &[u32]) {
        for &ty in types {
            e.map(ty, 0x18);
            e.mem.write(ty + 8, format!(".?AV{ty:08x}@@\0").as_bytes());
        }
    }

    /// A class whose objects, cast from any of `sources`, find each `(type, offset)` of `finds` at
    /// that offset: its complete object locator (the object at offset 0 of its complete object, no
    /// constructor displacement), for the word before the class's vtables ([`Rtti::give`]).
    pub fn class(&mut self, e: &mut Engine, finds: &[(u32, u32)], sources: &[u32]) -> u32 {
        let bases: Vec<(u32, u32)> = finds
            .iter()
            .copied()
            .chain(sources.iter().map(|&ty| (ty, 0)))
            .collect();
        let locator = self.take(0x14);
        let hierarchy = self.take(0x10);
        let array = self.take(4 * bases.len() as u32);
        e.mem.set_u32(locator, 0);
        e.mem.set_u32(locator + 4, 0);
        e.mem.set_u32(locator + 8, 0);
        e.mem.set_u32(locator + 0xc, 0);
        e.mem.set_u32(locator + 0x10, hierarchy);
        e.mem.set_u32(hierarchy, 0);
        e.mem.set_u32(hierarchy + 4, 0);
        e.mem.set_u32(hierarchy + 8, bases.len() as u32);
        e.mem.set_u32(hierarchy + 0xc, array);
        for (i, (ty, offset)) in bases.into_iter().enumerate() {
            let base = self.take(0x1c);
            e.mem.set_u32(array + 4 * i as u32, base);
            e.mem.set_u32(base, ty);
            e.mem.set_u32(base + 4, 0);
            e.mem.set_u32(base + 8, offset);
            e.mem.set_u32(base + 0xc, u32::MAX);
            e.mem.set_u32(base + 0x10, 0);
            e.mem.set_u32(base + 0x14, 0);
            e.mem.set_u32(base + 0x18, 0);
        }
        locator
    }

    /// Gives `vtable` the complete object locator `locator`, in the word before it.
    pub fn give(e: &mut Engine, vtable: u32, locator: u32) {
        e.mem.set_u32(vtable - 4, locator);
    }
}
