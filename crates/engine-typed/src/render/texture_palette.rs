//! The texture palette (`BSTexturePalette`, Xbox PDB): seven `BSTexMap` hash tables, one per size
//! class, of the loaded textures, and a `BSEntryMap` from a file entry to the palette item of its
//! texture, behind two globals and one spin lock (`AddCrit`).
//!
//! **Native.** Every read, store and call stays the exe's, in its order. Typed calls: this module's
//! own members. Called by address: the two overridable members (`BSTexMap::Remove`, `00a61890`, and
//! the entry map's lookup, `00a61a60`, which nv-rs's crash fixes replace; they stay translations and
//! are not in this module), the spin lock's entry (`0040fbf0`), the memory manager, `tolower`,
//! `memset`, `FindTexturePathOffset`, the vector constructor and the texture's file entry
//! (`00c5d560`). The texture's virtual calls (its name at 0x9c, its sides at 0x94 and 0x98, its
//! `DeleteThis` at 4) stay virtual. No extender wraps or patches a member.
//!
//! The purge and the removal by path keep the translation's frames: the iterator and the answered
//! texture where the exe has them; the exe's spills of the walked item, map offset and count are
//! not written, as no code reads them from there.
//!
//! **Which thread.** The family's row, [`Threads::Both`](engine_core::typed::Threads::Both). No
//! floats.

use super::FAMILY;
use crate::image;
use engine_core::ptr::{Layout, Ptr};
use engine_core::{args, typed_call, Engine};

/// `pTexMapA`: the array of seven `BSTexMap`.
const TEX_MAP_ARRAY: u32 = 0x011f_4464;
/// `pEntryMap`: the `BSEntryMap`, null until the palette exists.
const ENTRY_MAP: u32 = 0x011f_4468;
/// `AddCrit`: the spin lock, its owner at +0 and its recursion count at +4.
const ADD_CRIT: u32 = 0x011f_4480;
const ADD_CRIT_COUNT: u32 = ADD_CRIT + 4;
/// `bPartiallyPurgedS`.
const PARTIALLY_PURGED: u32 = 0x011f_4461;
/// `iMaxTexturesToPurgeS` (signed).
const MAX_TEXTURES_TO_PURGE: u32 = 0x011a_95fc;
/// The `MemoryManager` singleton.
const HEAP: u32 = 0x011f_6238;
/// The thread's allocator context word in its TLS block, and the context the palette allocates in.
const TLS_ALLOCATOR_CONTEXT: u32 = 0x2b4;
const PALETTE_CONTEXT: u32 = 0xf;

const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const FIND_TEXTURE_PATH_OFFSET: u32 = 0x00af_4170;
const TEX_MAP_CONSTRUCTOR: u32 = 0x00a6_1590;
const FILE_ENTRY_OF_TEXTURE: u32 = 0x00c5_d560;
/// Overridable (`overridable.tsv`): always by address.
const TEX_MAP_REMOVE: u32 = 0x00a6_1890;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The texture's virtual slots: `DeleteThis`, its two sides and the holder of its name.
const SLOT_DELETE_THIS: u32 = 4;
const SLOT_WIDTH: u32 = 0x94;
const SLOT_HEIGHT: u32 = 0x98;
const SLOT_NAME: u32 = 0x9c;
const REF_COUNT: u32 = 4;
/// What a texture's count is when only the palette and the purge's walker hold it.
const ONLY_PALETTE_REFERENCES: u32 = 2;
/// `.`: a key's extension starts there when three characters follow it.
const DOT: i32 = 0x2e;
const EXTENSION_LENGTH: u32 = 3;
const HASH_MULTIPLIER: u32 = 0x21;

const MAP_COUNT: u32 = 7;
const MAP_BUCKETS: u32 = 0x2c9;
const ENTRY_BUCKETS: u32 = 0x3e9;
const ENTRY_KEY_SHIFT: u32 = 4;
const MAP_SIZE: u32 = BSTexMap::SIZE;
const ITEM_SIZE: u32 = BSTexMapItem::SIZE;
const ENTRY_NODE_SIZE: u32 = 8;
/// The block of the seven maps: their count word in front.
const MAP_ARRAY_BLOCK: u32 = 4 + MAP_COUNT * MAP_SIZE;
/// The size-class thresholds of the larger side: 1024, 512, 256 and 128.
const CLASS_LIMITS: [(u32, u32); 4] = [(0x400, 4), (0x200, 3), (0x100, 2), (0x80, 1)];
/// The purge's frame (`SUB ESP,0x1c` and four pushes) and its locals from the base 0xc above its
/// bottom: the answered texture at +0x8 and the iterator at +0x14.
const PURGE_FRAME: u32 = 0x2c;
const PURGE_BASE: u32 = 0xc;
const PURGE_OUT: u32 = 0x8;
const PURGE_ITERATOR: u32 = 0x14;
/// The removal by path's frame (`PUSH ECX` and two pushes), the answered texture in the `ECX` slot.
const REMOVE_BY_PATH_FRAME: u32 = 0xc;
const REMOVE_BY_PATH_OUT: u32 = 0x8;

image! {
    /// `BSTexMapItem` (Xbox PDB): one texture in a size class.
    pub struct BSTexMapItem / BSTexMapItemImage: 0x10 {
        /// `spTexture` (Xbox PDB).
        0x00 spTexture: u32,
        /// `pFileEntry` (Xbox PDB): its key in the entry map.
        0x04 pFileEntry: u32,
        /// `pNext` (Xbox PDB).
        0x08 pNext: u32,
        /// `sPriority` (Xbox PDB): its size class.
        0x0c sPriority: u16,
        /// `sNameBaseOffset` (Xbox PDB): where the key starts in the texture's name.
        0x0e sNameBaseOffset: i16,
    }

    /// `BSTexMap` (Xbox PDB).
    pub struct BSTexMap / BSTexMapImage: 0xb28 {
        /// `pItemA` (Xbox PDB): the bucket heads.
        0x000 pItemA: [u32; 0x2c9],
        /// `iCount` (Xbox PDB).
        0xb24 iCount: u32,
    }

    /// `BSEntryMap` (Xbox PDB): buckets of two-word nodes (item, next).
    pub struct BSEntryMap / BSEntryMapImage: 0xfa8 {
        /// `pItemA` (Xbox PDB).
        0x000 pItemA: [u32; 0x3e9],
        /// `iCount` (Xbox PDB).
        0xfa4 iCount: u32,
    }

    /// `BSTexMapIterator` (Xbox PDB).
    pub struct BSTexMapIterator / BSTexMapIteratorImage: 0xc {
        /// `pItem` (Xbox PDB).
        0x00 pItem: u32,
        /// `iIndex` (Xbox PDB): the bucket of `pItem`.
        0x04 iIndex: u32,
        /// `iPriority` (Xbox PDB): the size class walked.
        0x08 iPriority: u32,
    }
}

const ITEM_TEXTURE: u32 = 0x0;
const ITEM_FILE_ENTRY: u32 = 0x4;
const ITEM_NEXT: u32 = 0x8;
const ITEM_PRIORITY: u32 = 0xc;
const ITEM_NAME_OFFSET: u32 = 0xe;
const NODE_ITEM: u32 = 0x0;
const NODE_NEXT: u32 = 0x4;
const MAP_COUNT_FIELD: u32 = 0xb24;
const ENTRY_COUNT_FIELD: u32 = 0xfa4;
const ITERATOR_ITEM: u32 = 0x0;
const ITERATOR_INDEX: u32 = 0x4;
const ITERATOR_PRIORITY: u32 = 0x8;

fn release(e: &mut Engine, object: u32) {
    if e.call(
        INTERLOCKED_DECREMENT,
        &args![object.wrapping_add(REF_COUNT)],
    )
    .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &[]);
    }
}

fn add_reference(e: &mut Engine, object: u32) {
    e.call(
        INTERLOCKED_INCREMENT,
        &args![object.wrapping_add(REF_COUNT)],
    );
}

/// `NiPointer` = the texture of `item`: the item's texture is read again after the old one's
/// release (`00a61988`), whose destructor may have changed it.
fn take_item_texture(e: &mut Engine, holder: u32, item: u32) {
    let old = e.mem.u32(holder);
    if old != e.mem.u32(item.wrapping_add(ITEM_TEXTURE)) {
        if old != 0 {
            release(e, old);
        }
        let texture = e.mem.u32(item.wrapping_add(ITEM_TEXTURE));
        e.mem.set_u32(holder, texture);
        if texture != 0 {
            add_reference(e, texture);
        }
    }
}

/// The low half of a register, as the exe's 16-bit stores of the class and name offset write it.
#[allow(clippy::cast_possible_truncation)]
fn low_half(word: u32) -> u16 {
    word as u16
}

fn heap_free(e: &mut Engine, block: u32) {
    e.call(DEALLOCATE, &args![HEAP, block]);
}

fn heap_allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(ALLOCATE, &args![HEAP, size]).u32()
}

fn tolower(e: &mut Engine, byte: u8) -> i32 {
    let c = i32::from(byte as i8) as u32;
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_67aa,
        crate::crt::string::tolower(e, c)
    ) as i32
}

fn lock(e: &mut Engine) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(ADD_CRIT), 0u32)
    );
}

/// The inlined leave of the spin lock.
fn unlock(e: &mut Engine) {
    let count = e.mem.u32(ADD_CRIT_COUNT).wrapping_sub(1);
    e.mem.set_u32(ADD_CRIT_COUNT, count);
    if count == 0 {
        e.mem.set_u32_release(ADD_CRIT, 0);
    }
}

/// The key of a texture past `FindTexturePathOffset`, and that offset.
fn texture_key(e: &mut Engine, texture: u32) -> (u32, u32) {
    let holder = e.vcall(texture, SLOT_NAME, &[]).u32();
    let name = e.mem.u32(holder);
    let offset = e.call(FIND_TEXTURE_PATH_OFFSET, &args![name, 1u32]).u32();
    (offset, name.wrapping_add(offset))
}

/// An item's stored key: its texture's name at its base offset (read after the name's call).
fn item_key(e: &mut Engine, item: u32) -> u32 {
    let texture = e.mem.u32(item.wrapping_add(ITEM_TEXTURE));
    let holder = e.vcall(texture, SLOT_NAME, &[]).u32();
    let offset = e.mem.u16(item.wrapping_add(ITEM_NAME_OFFSET)) as i16;
    (i32::from(offset) as u32).wrapping_add(e.mem.u32(holder))
}

fn tex_map(e: &Engine, priority: u32) -> u32 {
    e.mem
        .u32(TEX_MAP_ARRAY)
        .wrapping_add(priority.wrapping_mul(MAP_SIZE))
}

fn entry_bucket(this: u32, file_entry: u32) -> u32 {
    this.wrapping_add((file_entry >> ENTRY_KEY_SHIFT) % ENTRY_BUCKETS * 4)
}

fn count_add(e: &mut Engine, at: u32, step: u32) {
    let count = e.mem.u32(at).wrapping_add(step);
    e.mem.set_u32(at, count);
}

// Typed from 00a614d0
/// `cdecl(wanted, stored)`: whether the key `wanted` is a case-blind prefix of `stored`, a `.`
/// with three characters after it in `wanted` ending the comparison when `stored` has a `.` there.
pub fn keys_match(e: &mut Engine, wanted: u32, stored: u32) -> bool {
    let (mut wanted, mut stored) = (wanted, stored);
    let mut character = e.mem.u8(wanted);
    while character != 0 {
        let wanted_lower = tolower(e, character);
        let stored_char = e.mem.u8(stored);
        wanted = wanted.wrapping_add(1);
        let stored_lower = tolower(e, stored_char);
        stored = stored.wrapping_add(1);
        if wanted_lower == DOT {
            if stored_lower != wanted_lower {
                return false;
            }
            if e.mem.u8(wanted.wrapping_add(EXTENSION_LENGTH)) == 0 {
                return true;
            }
        } else if wanted_lower != stored_lower {
            return false;
        }
        character = e.mem.u8(wanted);
    }
    true
}

// Typed from 00a61530
/// `BSTexMap::KeyToHashIndex` (Xbox PDB; cdecl): `hash * 33 + lowercase` up to the end or an
/// extension's `.`, modulo the buckets.
pub fn key_to_hash_index(e: &mut Engine, key: u32) -> u32 {
    let mut at = key;
    let mut hash = 0u32;
    let mut character = e.mem.u8(at);
    while character != 0 {
        let lower = tolower(e, character);
        at = at.wrapping_add(1);
        if lower == DOT && e.mem.u8(at.wrapping_add(EXTENSION_LENGTH)) == 0 {
            break;
        }
        hash = hash
            .wrapping_mul(HASH_MULTIPLIER)
            .wrapping_add(lower as u32);
        character = e.mem.u8(at);
    }
    hash % MAP_BUCKETS
}

// Typed from 00a61590
/// The `BSTexMap` constructor (thiscall): `memset` of the buckets, the count cleared; answers
/// `this`.
pub fn tex_map_new(e: &mut Engine, this: Ptr) -> Ptr {
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, this.addr(), 0u32, MAP_COUNT_FIELD)
    );
    e.mem.set_u32(this.addr().wrapping_add(MAP_COUNT_FIELD), 0);
    this
}

// Typed from 00a615c0
/// Empties the `BSEntryMap` (thiscall): each node's item loses its file entry, the node is freed.
pub fn entry_map_clear(e: &mut Engine, this: Ptr<BSEntryMap>) {
    let this = this.addr();
    for index in 0..ENTRY_BUCKETS {
        let bucket = this.wrapping_add(index * 4);
        let mut node = e.mem.u32(bucket);
        while node != 0 {
            let item = e.mem.u32(node.wrapping_add(NODE_ITEM));
            let next = e.mem.u32(node.wrapping_add(NODE_NEXT));
            e.mem.set_u32(item.wrapping_add(ITEM_FILE_ENTRY), 0);
            heap_free(e, node);
            node = next;
        }
        e.mem.set_u32(bucket, 0);
    }
    e.mem.set_u32(this.wrapping_add(ENTRY_COUNT_FIELD), 0);
}

// Typed from 00a61610
/// Adds `item` under `file_entry` (thiscall, `RET 8`): the key into the item, a node at the
/// bucket's head; a failed node clears the bucket. The count grows either way.
pub fn entry_map_add(e: &mut Engine, this: Ptr<BSEntryMap>, file_entry: u32, item: u32) {
    let this = this.addr();
    let bucket = entry_bucket(this, file_entry);
    e.mem
        .set_u32(item.wrapping_add(ITEM_FILE_ENTRY), file_entry);
    let node = heap_allocate(e, ENTRY_NODE_SIZE);
    if node != 0 {
        let head = e.mem.u32(bucket);
        e.mem.set_u32(node.wrapping_add(NODE_ITEM), item);
        e.mem.set_u32(node.wrapping_add(NODE_NEXT), head);
        e.mem.set_u32(bucket, node);
    } else {
        e.mem.set_u32(bucket, 0);
    }
    count_add(e, this.wrapping_add(ENTRY_COUNT_FIELD), 1);
}

// Typed from 00a61670
/// `BSEntryMap::Remove` (Xbox PDB; thiscall, `RET 4`): the first node whose item has
/// `file_entry` is unlinked and freed, the item's file entry cleared; answers the item or 0.
pub fn entry_map_remove(e: &mut Engine, this: Ptr<BSEntryMap>, file_entry: u32) -> u32 {
    let this = this.addr();
    let bucket = entry_bucket(this, file_entry);
    let mut previous = 0;
    let mut node = e.mem.u32(bucket);
    while node != 0 {
        let item = e.mem.u32(node.wrapping_add(NODE_ITEM));
        if e.mem.u32(item.wrapping_add(ITEM_FILE_ENTRY)) == file_entry {
            let next = e.mem.u32(node.wrapping_add(NODE_NEXT));
            if previous != 0 {
                e.mem.set_u32(previous + NODE_NEXT, next);
            } else {
                e.mem.set_u32(bucket, next);
            }
            let item = e.mem.u32(node.wrapping_add(NODE_ITEM));
            count_add(e, this.wrapping_add(ENTRY_COUNT_FIELD), u32::MAX);
            heap_free(e, node);
            e.mem.set_u32(item.wrapping_add(ITEM_FILE_ENTRY), 0);
            return item;
        }
        previous = node;
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
    }
    0
}

/// The first item of the map at `map` into the iterator (item, bucket, the item's class), when
/// the map counts any; the iterator's item and bucket are cleared first.
fn first_of_map(e: &mut Engine, iterator: u32, map: u32) {
    e.mem.set_u32(iterator.wrapping_add(ITERATOR_INDEX), 0);
    e.mem.set_u32(iterator.wrapping_add(ITERATOR_ITEM), 0);
    if e.mem.u32(map.wrapping_add(MAP_COUNT_FIELD)) == 0 {
        return;
    }
    for index in 0..MAP_BUCKETS {
        let head = e.mem.u32(map.wrapping_add(index * 4));
        if head != 0 {
            e.mem.set_u32(iterator.wrapping_add(ITERATOR_INDEX), index);
            e.mem.set_u32(iterator.wrapping_add(ITERATOR_ITEM), head);
            let class = u32::from(e.mem.u16(head.wrapping_add(ITEM_PRIORITY)));
            e.mem
                .set_u32(iterator.wrapping_add(ITERATOR_PRIORITY), class);
            return;
        }
    }
}

// Typed from 00a616e0
/// `cdecl(iterator)`: the first item of the largest size class that has one; whether there is.
pub fn iterator_begin(e: &mut Engine, iterator: Ptr<BSTexMapIterator>) -> bool {
    let iterator = iterator.addr();
    let mut offset = MAP_COUNT * MAP_SIZE;
    loop {
        offset -= MAP_SIZE;
        let map = e.mem.u32(TEX_MAP_ARRAY).wrapping_add(offset);
        first_of_map(e, iterator, map);
        let found = e.mem.u32(iterator.wrapping_add(ITERATOR_ITEM)) != 0;
        if found || offset == 0 {
            return found;
        }
    }
}

// Typed from 00a61750
/// `cdecl(texture)`: the size class of the larger side (height through 0x98 first, then width
/// through 0x94).
pub fn size_class(e: &mut Engine, texture: u32) -> u32 {
    let height = e.vcall(texture, SLOT_HEIGHT, &[]).u32();
    let width = e.vcall(texture, SLOT_WIDTH, &[]).u32();
    let largest = if width > height { width } else { height };
    CLASS_LIMITS
        .iter()
        .find(|(limit, _)| largest >= *limit)
        .map_or(0, |(_, class)| *class)
}

// Typed from 00a617c0
/// `thiscall(map, texture)`, `RET 4`: the texture's item by key, or a new one at its bucket's
/// head (a reference taken); a failed allocation writes through address 0, as the exe does.
pub fn find_or_add(e: &mut Engine, this: Ptr<BSTexMap>, texture: u32) -> u32 {
    let this = this.addr();
    let (offset, key) = texture_key(e, texture);
    let bucket: u32 = typed_call!(FAMILY, 0x00a6_1530, key_to_hash_index(e, key));
    let slot = this.wrapping_add(bucket.wrapping_mul(4));
    let mut item = e.mem.u32(slot);
    while item != 0 {
        let stored = item_key(e, item);
        let same: bool = typed_call!(FAMILY, 0x00a6_14d0, keys_match(e, key, stored));
        if same {
            return item;
        }
        item = e.mem.u32(item.wrapping_add(ITEM_NEXT));
    }
    let item = heap_allocate(e, ITEM_SIZE);
    if item != 0 {
        let head = e.mem.u32(slot);
        e.mem.set_u32(item.wrapping_add(ITEM_TEXTURE), texture);
        add_reference(e, texture);
        e.mem.set_u32(item.wrapping_add(ITEM_FILE_ENTRY), 0);
        e.mem.set_u32(item.wrapping_add(ITEM_NEXT), head);
        e.mem.set_u16(item.wrapping_add(ITEM_PRIORITY), 0);
        e.mem.set_u16(item.wrapping_add(ITEM_NAME_OFFSET), 0);
    }
    e.mem
        .set_u16(item.wrapping_add(ITEM_NAME_OFFSET), low_half(offset));
    e.mem.set_u32(slot, item);
    count_add(e, this.wrapping_add(MAP_COUNT_FIELD), 1);
    item
}

// Typed from 00a61920
/// `thiscall(map, bucket, key, out)`, `RET 0xc`: the item of `key` in the bucket; its texture
/// into the `NiPointer` at `out`; whether one was found.
pub fn bucket_find(e: &mut Engine, this: Ptr<BSTexMap>, bucket: u32, key: u32, out: u32) -> bool {
    let mut item = e.mem.u32(this.addr().wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let stored = item_key(e, item);
        let same: bool = typed_call!(FAMILY, 0x00a6_14d0, keys_match(e, key, stored));
        if same {
            take_item_texture(e, out, item);
            return true;
        }
        item = e.mem.u32(item.wrapping_add(ITEM_NEXT));
    }
    false
}

// Typed from 00a619b0
/// `thiscall(map, iterator, out)`, `RET 8`: the current item's texture into `out`, the iterator
/// on to the next item of the map (the next non-empty bucket); whether it still has one.
pub fn iterator_next(
    e: &mut Engine,
    this: Ptr<BSTexMap>,
    iterator: Ptr<BSTexMapIterator>,
    out: u32,
) -> bool {
    let (map, iterator) = (this.addr(), iterator.addr());
    let item_at = iterator.wrapping_add(ITERATOR_ITEM);
    let index_at = iterator.wrapping_add(ITERATOR_INDEX);
    let current = e.mem.u32(item_at);
    if current != 0 {
        take_item_texture(e, out, current);
        let current = e.mem.u32(item_at);
        let next = e.mem.u32(current.wrapping_add(ITEM_NEXT));
        e.mem.set_u32(item_at, next);
        if next == 0 {
            count_add(e, index_at, 1);
            while e.mem.u32(index_at) < MAP_BUCKETS {
                let index = e.mem.u32(index_at);
                let head = e.mem.u32(map.wrapping_add(index.wrapping_mul(4)));
                if head != 0 {
                    e.mem.set_u32(item_at, head);
                    break;
                }
                count_add(e, index_at, 1);
            }
        }
    }
    e.mem.u32(item_at) != 0
}

// Typed from 00a61ad0
/// `cdecl()`: makes the palette, a zeroed entry map and the block of seven `BSTexMap`s, in the
/// palette's allocator context (the thread's TLS word +0x2b4, restored); a failed allocation leaves
/// its global null. Clears the partially-purged flag.
pub fn create(e: &mut Engine) {
    let tls = e.tls();
    let context_at = tls.wrapping_add(TLS_ALLOCATOR_CONTEXT);
    let previous = e.mem.u32(context_at);
    e.mem.set_u32(context_at, PALETTE_CONTEXT);
    let entry_map = heap_allocate(e, BSEntryMap::SIZE);
    if entry_map != 0 {
        let _: u32 = typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, entry_map, 0u32, ENTRY_COUNT_FIELD)
        );
        e.mem.set_u32(entry_map.wrapping_add(ENTRY_COUNT_FIELD), 0);
    }
    e.mem.set_u32(ENTRY_MAP, entry_map);
    let block = heap_allocate(e, MAP_ARRAY_BLOCK);
    let mut maps = 0;
    if block != 0 {
        e.mem.set_u32(block, MAP_COUNT);
        maps = block.wrapping_add(4);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                maps,
                MAP_SIZE,
                MAP_COUNT as i32,
                TEX_MAP_CONSTRUCTOR
            )
        );
        e.mem.set_u32(TEX_MAP_ARRAY, maps);
    }
    e.mem.set_u32(context_at, previous);
    if block == 0 {
        e.mem.set_u32(TEX_MAP_ARRAY, maps);
    }
    e.mem.set_u8(PARTIALLY_PURGED, 0);
}

// Typed from 00a61b90
/// `BSTexturePalette::GetTexture_ov2` (Xbox PDB; cdecl(path, out)): under the lock, `out` is
/// released and cleared, then the path's key is looked up in the size classes from the largest
/// down; whether it was found.
pub fn get_texture_by_path(e: &mut Engine, path: u32, out: u32) -> bool {
    if e.mem.u32(ENTRY_MAP) == 0 {
        return false;
    }
    lock(e);
    let offset = e.call(FIND_TEXTURE_PATH_OFFSET, &args![path, 1u32]).u32();
    let key = offset.wrapping_add(path);
    let bucket: u32 = typed_call!(FAMILY, 0x00a6_1530, key_to_hash_index(e, key));
    let held = e.mem.u32(out);
    if held != 0 {
        release(e, held);
        e.mem.set_u32(out, 0);
    }
    let mut found = false;
    for priority in (0..MAP_COUNT).rev() {
        let map = Ptr::new(tex_map(e, priority));
        found = typed_call!(FAMILY, 0x00a6_1920, bucket_find(e, map, bucket, key, out));
        if found {
            break;
        }
    }
    unlock(e);
    found
}

// Typed from 00a61c50
/// `BSTexturePalette::SetTexture` (Xbox PDB; cdecl(texture, file entry)): the texture's item in
/// its size class gets the class, and, when it has no file entry, one in the entry map (the one
/// given, else `00c5d560`'s, else none).
pub fn set_texture(e: &mut Engine, texture: u32, file_entry: u32) {
    if e.mem.u32(ENTRY_MAP) == 0 {
        return;
    }
    lock(e);
    let priority: u32 = typed_call!(FAMILY, 0x00a6_1750, size_class(e, texture));
    let map = Ptr::new(tex_map(e, priority));
    let item: u32 = typed_call!(FAMILY, 0x00a6_17c0, find_or_add(e, map, texture));
    let had_entry = e.mem.u32(item.wrapping_add(ITEM_FILE_ENTRY)) != 0;
    e.mem
        .set_u16(item.wrapping_add(ITEM_PRIORITY), low_half(priority));
    if !had_entry {
        let entry = if file_entry != 0 {
            file_entry
        } else {
            e.call(FILE_ENTRY_OF_TEXTURE, &args![texture]).u32()
        };
        if entry != 0 {
            let entry_map = Ptr::new(e.mem.u32(ENTRY_MAP));
            typed_call!(
                FAMILY,
                0x00a6_1610,
                entry_map_add(e, entry_map, entry, item)
            );
        }
    }
    unlock(e);
}

// Typed from 00a61cd0
/// `BSTexturePalette::PurgeUnusedTextures` (Xbox PDB; cdecl): walks every texture from the
/// largest class down and removes each one only the palette and the walker hold (count 2) from the
/// entry map and its class, up to `iMaxTexturesToPurgeS`.
pub fn purge_unused_textures(e: &mut Engine) {
    if e.mem.u32(ENTRY_MAP) == 0 {
        return;
    }
    lock(e);
    e.with_stack(PURGE_FRAME, |e, frame| {
        let base = frame.addr() + PURGE_BASE;
        let iterator = base + PURGE_ITERATOR;
        let out = base + PURGE_OUT;
        e.mem.set_u8(PARTIALLY_PURGED, 0);
        let started: bool = typed_call!(FAMILY, 0x00a6_16e0, iterator_begin(e, Ptr::new(iterator)));
        if !started {
            return;
        }
        let mut removed: i32 = 0;
        loop {
            let class = e.mem.u32(iterator + ITERATOR_PRIORITY);
            let item = e.mem.u32(iterator + ITERATOR_ITEM);
            let offset = class.wrapping_mul(MAP_SIZE);
            let map = Ptr::new(e.mem.u32(TEX_MAP_ARRAY).wrapping_add(offset));
            let mut more: bool = typed_call!(
                FAMILY,
                0x00a6_19b0,
                iterator_next(e, map, Ptr::new(iterator), out)
            );
            if !more {
                let mut class = e.mem.u32(iterator + ITERATOR_PRIORITY);
                loop {
                    if class == 0 {
                        e.mem.set_u32(iterator + ITERATOR_PRIORITY, u32::MAX);
                        break;
                    }
                    class -= 1;
                    e.mem.set_u32(iterator + ITERATOR_PRIORITY, class);
                    let lower = tex_map(e, class);
                    first_of_map(e, iterator, lower);
                    if e.mem.u32(iterator + ITERATOR_ITEM) != 0 {
                        more = true;
                        break;
                    }
                }
            }
            let texture = e.mem.u32(out);
            if texture != 0 && e.mem.u32(texture + REF_COUNT) == ONLY_PALETTE_REFERENCES {
                let file_entry = e.mem.u32(item.wrapping_add(ITEM_FILE_ENTRY));
                if file_entry != 0 {
                    let entry_map = Ptr::new(e.mem.u32(ENTRY_MAP));
                    let _: u32 = typed_call!(
                        FAMILY,
                        0x00a6_1670,
                        entry_map_remove(e, entry_map, file_entry)
                    );
                }
                let map = e.mem.u32(TEX_MAP_ARRAY).wrapping_add(offset);
                e.call(TEX_MAP_REMOVE, &args![map, item]);
                removed += 1;
            }
            if !(more && removed < e.mem.u32(MAX_TEXTURES_TO_PURGE) as i32) {
                break;
            }
        }
        let texture = e.mem.u32(out);
        if texture != 0 {
            release(e, texture);
        }
    });
    unlock(e);
}

// Typed from 00a61e60
/// `BSTexturePalette::GetItemFor` (Xbox PDB; cdecl(texture)): the item holding exactly this
/// texture in its key's bucket of each class, smallest first; 0 when none.
pub fn get_item_for(e: &mut Engine, texture: u32) -> u32 {
    let (_, key) = texture_key(e, texture);
    let bucket: u32 = typed_call!(FAMILY, 0x00a6_1530, key_to_hash_index(e, key));
    let mut slot = e
        .mem
        .u32(TEX_MAP_ARRAY)
        .wrapping_add(bucket.wrapping_mul(4));
    for _ in 0..MAP_COUNT {
        let mut item = e.mem.u32(slot);
        while item != 0 {
            if e.mem.u32(item.wrapping_add(ITEM_TEXTURE)) == texture {
                return item;
            }
            item = e.mem.u32(item.wrapping_add(ITEM_NEXT));
        }
        slot = slot.wrapping_add(MAP_SIZE);
    }
    0
}

// Typed from 00a61ec0
/// Empties a `BSTexMap` (thiscall): each item's texture released and the item freed.
pub fn tex_map_clear(e: &mut Engine, this: Ptr<BSTexMap>) {
    let this = this.addr();
    for index in 0..MAP_BUCKETS {
        let bucket = this.wrapping_add(index * 4);
        let mut item = e.mem.u32(bucket);
        while item != 0 {
            let texture = e.mem.u32(item.wrapping_add(ITEM_TEXTURE));
            let next = e.mem.u32(item.wrapping_add(ITEM_NEXT));
            if texture != 0 {
                release(e, texture);
            }
            heap_free(e, item);
            item = next;
        }
        e.mem.set_u32(bucket, 0);
    }
    e.mem.set_u32(this.wrapping_add(MAP_COUNT_FIELD), 0);
}

// Typed from 00a61f30
/// `BSTexturePalette::RemoveTexture` (Xbox PDB; cdecl(texture)): its item out of the entry map
/// and its class (`00a61890`, by address); whether it was there.
pub fn remove_texture(e: &mut Engine, texture: u32) -> bool {
    if e.mem.u32(ENTRY_MAP) == 0 {
        return false;
    }
    lock(e);
    let item: u32 = typed_call!(FAMILY, 0x00a6_1e60, get_item_for(e, texture));
    let removed = item != 0;
    if removed {
        let file_entry = e.mem.u32(item.wrapping_add(ITEM_FILE_ENTRY));
        if file_entry != 0 {
            let entry_map = Ptr::new(e.mem.u32(ENTRY_MAP));
            let _: u32 = typed_call!(
                FAMILY,
                0x00a6_1670,
                entry_map_remove(e, entry_map, file_entry)
            );
        }
        let class = u32::from(e.mem.u16(item.wrapping_add(ITEM_PRIORITY)));
        let map = tex_map(e, class);
        e.call(TEX_MAP_REMOVE, &args![map, item]);
    }
    unlock(e);
    removed
}

// Typed from 00a61fb0
/// `BSTexturePalette::RemoveTexture_ov2` (Xbox PDB; cdecl(path)): the texture of the path looked
/// up and removed under the lock, the lookup's reference released after it.
pub fn remove_texture_by_path(e: &mut Engine, path: u32) -> bool {
    if e.mem.u32(ENTRY_MAP) == 0 {
        return false;
    }
    e.with_stack(REMOVE_BY_PATH_FRAME, |e, frame| {
        let out = frame.addr() + REMOVE_BY_PATH_OUT;
        lock(e);
        let mut removed = false;
        let found: bool = typed_call!(FAMILY, 0x00a6_1b90, get_texture_by_path(e, path, out));
        let texture = e.mem.u32(out);
        if found {
            removed = typed_call!(FAMILY, 0x00a6_1f30, remove_texture(e, texture));
        }
        unlock(e);
        if texture != 0 {
            release(e, texture);
        }
        removed
    })
}
