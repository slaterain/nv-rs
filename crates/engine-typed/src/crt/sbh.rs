//! The small-block heap of the translation's `units/crt/sbh.rs` (batch core-012, LIBCMT's
//! `sbheap.c` of MSVC 2008): `___sbh_free_block`, `___sbh_alloc_new_region`,
//! `___sbh_resize_block` and `___sbh_alloc_block`, with the wide stream opener the file also holds
//! (`_tmpfile_helper`, the shape of `_wfsopen`).
//!
//! The heap's structures: the region headers (`__sbh_pHeaderList`, `__sbh_cntHeaderList` of them,
//! room for `__sbh_sizeHeaderList`), 0x14 bytes each: `+0` and `+4` the masks of the free lists any
//! group of the region has blocks on (lists 0 to 31 from bit 31 of `+0`, lists 32 to 63 from bit 31
//! of `+4`), `+8` the mask of the region's uncommitted groups, `+0xc` the region's base (1 MB
//! reserved, 32 groups of 0x8000 bytes) and `+0x10` its data (0x41c4 bytes: `+0` the last group
//! used, `+4` 64 counts of groups with blocks on each list (list 63's at `+0x43`),
//! `+0x44` and `+0xc4` each group's list masks as in the header, `+0x144` the groups' data, 0x204
//! bytes each: a count of used blocks, then 64 list heads of 8 bytes `{forward, back}` at `+4` and
//! `+8`). A block has its size at `-4` (bit 0 set when in use) and again in its last word; a free
//! block links into the list of its size (`size / 16 - 1`, at most 63) through `+4` (forward) and
//! `+8` (back).
//!
//! The list words are read and written one at a time, in the exe's order: a block that is its
//! list's only one has both links on the list's head, and the reads after each write see it.
//! `__sbh_alloc_new_group`, `_wopenfile` and `_tmpfile_helper`'s `__finally` block are called by
//! address, as are the KERNEL32 imports; `memmove`, `_errno`, the invalid-parameter report and
//! `_getstream` are this family's. The structured exception frame of `_tmpfile_helper` is not
//! modelled, as in the translation: its `__finally` block is called on both ways out, as the exe's
//! frame and its local unwind run it.

use super::{math, mem, runtime, signed, stream, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__sbh_cntHeaderList` (`01270930`), `__sbh_pHeaderList` (`01270934`), `__sbh_pHeaderScan`
/// (`0127093c`, where a search starts), `__sbh_sizeHeaderList` (`01270940`), `__sbh_pHeaderDefer`
/// (`01270734`) and `__sbh_indGroupDefer` (`01270944`: the emptied group kept committed until
/// another empties), and `_crtheap` (`012705bc`).
const HEADER_COUNT: u32 = 0x0127_0930;
const HEADER_LIST: u32 = 0x0127_0934;
const HEADER_SCAN: u32 = 0x0127_093c;
const HEADER_SIZE: u32 = 0x0127_0940;
const DEFER_HEADER: u32 = 0x0127_0734;
const DEFER_GROUP: u32 = 0x0127_0944;
const CRT_HEAP: u32 = 0x0127_05bc;
/// The KERNEL32 import slots (stdcall): `VirtualFree` (address, size, type), `VirtualAlloc`
/// (address, size, type, protection), `HeapReAlloc` (heap, flags, block, size), `HeapAlloc` (heap,
/// flags, size) and `HeapFree` (heap, flags, block).
const VIRTUAL_FREE: u32 = 0x00fd_f10c;
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const HEAP_REALLOC: u32 = 0x00fd_f19c;
const HEAP_ALLOC: u32 = 0x00fd_f1a0;
const HEAP_FREE: u32 = 0x00fd_f1a4;
/// `__sbh_alloc_new_group` (`00ede629`, cdecl: the header), `_wopenfile` (`00edfbfa`, cdecl: name,
/// mode, share flag, stream) and `_tmpfile_helper`'s `__finally` block (`00ecf05a`: the stream).
const SBH_ALLOC_NEW_GROUP: u32 = 0x00ed_e629;
const WOPENFILE: u32 = 0x00ed_fbfa;
const TMPFILE_HELPER_FINALLY: u32 = 0x00ec_f05a;
/// A region header's size, a group's data's size and a group's reach.
const HEADER: u32 = 0x14;
const GROUP_DATA: u32 = 0x204;
const GROUP_SHIFT: u32 = 15;
/// `errno`'s `EINVAL` and `EMFILE`.
const EINVAL: u32 = 0x16;
const EMFILE: u32 = 0x18;

/// The free list of a block size: `size / 16 - 1` (arithmetic), at most 63 compared unsigned (a
/// size below 16 gives 63).
fn list_of(size: u32) -> u32 {
    unsigned((signed(size) >> 4).wrapping_sub(1)).min(0x3f)
}

/// A list's bit in its mask word (the shift's low five bits, as `SHR` takes them).
fn list_bit(list: u32) -> u32 {
    0x8000_0000u32 >> (list & 0x1f)
}

/// Whether a list's bit lives in the low mask word: lists below 32, a signed compare.
fn low_list(list: u32) -> bool {
    signed(list) < 0x20
}

/// The mask word of `list`: `low` for the low lists, `high` for the rest.
fn mask_word(list: u32, low: u32, high: u32) -> u32 {
    if low_list(list) {
        low
    } else {
        high
    }
}

/// One region's view: its header, its data and the group a block is in.
#[derive(Clone, Copy)]
struct Group {
    header: u32,
    region: u32,
    index: u32,
    data: u32,
}

impl Group {
    /// The group `block` lies in, in the region `header` describes.
    fn of(e: &Engine, header: u32, block: u32) -> Group {
        let region = e.mem.u32(header.wrapping_add(0x10));
        let index = block.wrapping_sub(e.mem.u32(header.wrapping_add(0xc))) >> GROUP_SHIFT;
        Group::at(header, region, index)
    }

    fn at(header: u32, region: u32, index: u32) -> Group {
        Group {
            header,
            region,
            index,
            data: index
                .wrapping_mul(GROUP_DATA)
                .wrapping_add(region)
                .wrapping_add(0x144),
        }
    }

    /// The group's mask word for `list` (`region + 0x44 + index * 4`, or `+0xc4`).
    fn mask(self, list: u32) -> u32 {
        let low = self
            .region
            .wrapping_add(self.index.wrapping_mul(4))
            .wrapping_add(0x44);
        mask_word(list, low, low.wrapping_add(0x80))
    }

    /// The region's count of groups with blocks on `list`.
    fn count(self, list: u32) -> u32 {
        self.region.wrapping_add(list).wrapping_add(4)
    }

    /// A free block about to leave the last place on its list: the list's bit cleared in the
    /// group's mask, the region's count for it counted down, and at 0 the bit cleared in the
    /// header's mask too.
    fn clear_list(self, e: &mut Engine, list: u32) {
        let keep = !list_bit(list);
        let mask = self.mask(list);
        let bits = e.mem.u32(mask) & keep;
        e.mem.set_u32(mask, bits);
        let count = self.count(list);
        let left = e.mem.u8(count).wrapping_sub(1);
        e.mem.set_u8(count, left);
        if left == 0 {
            let word = mask_word(list, self.header, self.header.wrapping_add(4));
            let bits = e.mem.u32(word) & keep;
            e.mem.set_u32(word, bits);
        }
    }

    /// A free block taken off `list`: the list's bits cleared first when it is the only one there.
    fn take(self, e: &mut Engine, block: u32, list: u32) {
        if only_one(e, block) {
            self.clear_list(e, list);
        }
        unlink(e, block);
    }

    /// A free block put at the end of `list`; when it is then the list's only block, the region's
    /// count for the list is counted up (setting the header's bit when it was 0) and the group's bit
    /// set.
    fn link(self, e: &mut Engine, block: u32, list: u32) {
        let head = self.data.wrapping_add(list.wrapping_mul(8));
        let last = e.mem.u32(head.wrapping_add(4));
        e.mem.set_u32(block.wrapping_add(8), head);
        e.mem.set_u32(block.wrapping_add(4), last);
        e.mem.set_u32(head.wrapping_add(4), block);
        let last = e.mem.u32(block.wrapping_add(4));
        e.mem.set_u32(last.wrapping_add(8), block);
        if !only_one(e, block) {
            return;
        }
        let count = self.count(list);
        let before = e.mem.u8(count);
        e.mem.set_u8(count, before.wrapping_add(1));
        let bit = list_bit(list);
        if before == 0 {
            let word = mask_word(list, self.header, self.header.wrapping_add(4));
            let bits = e.mem.u32(word) | bit;
            e.mem.set_u32(word, bits);
        }
        let mask = self.mask(list);
        let bits = e.mem.u32(mask) | bit;
        e.mem.set_u32(mask, bits);
    }
}

/// Whether a free block is its list's only one: its two links are the same (the list's head).
fn only_one(e: &Engine, block: u32) -> bool {
    e.mem.u32(block.wrapping_add(4)) == e.mem.u32(block.wrapping_add(8))
}

/// A free block taken off its list: its back neighbour's forward link becomes its forward link,
/// then its forward neighbour's back link its back link.
fn unlink(e: &mut Engine, block: u32) {
    let back = e.mem.u32(block.wrapping_add(8));
    let forward = e.mem.u32(block.wrapping_add(4));
    e.mem.set_u32(back.wrapping_add(4), forward);
    let forward = e.mem.u32(block.wrapping_add(4));
    let back = e.mem.u32(block.wrapping_add(8));
    e.mem.set_u32(forward.wrapping_add(8), back);
}

/// A block's size word at its start and in its last word.
fn set_sizes(e: &mut Engine, entry: u32, size: u32) {
    e.mem.set_u32(entry, size);
    e.mem
        .set_u32(size.wrapping_add(entry).wrapping_sub(4), size);
}

/// The group a header kept for decommitting is given up: decommitted, its bit set in the header's
/// uncommitted mask, its region's list masks for it cleared and list 63's count of groups dropped
/// (the group was one free block on list 63; at 0 the list's bit, bit 0 of the header's `+4`, is
/// cleared); a region with every group uncommitted is released, its header taken
/// out of the list (the ones after it moved down) and the scan start reset. Answers `header` as it
/// is after that (moved down with the list when it was after the released one).
fn give_up_deferred(e: &mut Engine, defer: u32, header: u32) -> u32 {
    let index = e.mem.u32(DEFER_GROUP);
    let at = (index << GROUP_SHIFT).wrapping_add(e.mem.u32(defer.wrapping_add(0xc)));
    e.call(VIRTUAL_FREE, &args![at, 0x8000u32, 0x4000u32]);
    let index = e.mem.u32(DEFER_GROUP);
    let defer = e.mem.u32(DEFER_HEADER);
    let groups = e.mem.u32(defer.wrapping_add(8)) | (0x8000_0000u32 >> (index & 0x1f));
    e.mem.set_u32(defer.wrapping_add(8), groups);
    let data = e.mem.u32(e.mem.u32(DEFER_HEADER).wrapping_add(0x10));
    let index = e.mem.u32(DEFER_GROUP);
    e.mem.set_u32(
        data.wrapping_add(index.wrapping_mul(4)).wrapping_add(0xc4),
        0,
    );
    let data = e.mem.u32(e.mem.u32(DEFER_HEADER).wrapping_add(0x10));
    let last_list_groups = e.mem.u8(data.wrapping_add(0x43)).wrapping_sub(1);
    e.mem.set_u8(data.wrapping_add(0x43), last_list_groups);
    let defer = e.mem.u32(DEFER_HEADER);
    let data = e.mem.u32(defer.wrapping_add(0x10));
    if e.mem.u8(data.wrapping_add(0x43)) == 0 {
        let word = e.mem.u32(defer.wrapping_add(4)) & !1;
        e.mem.set_u32(defer.wrapping_add(4), word);
    }
    let defer = e.mem.u32(DEFER_HEADER);
    if e.mem.u32(defer.wrapping_add(8)) != u32::MAX {
        return header;
    }
    let base = e.mem.u32(defer.wrapping_add(0xc));
    e.call(VIRTUAL_FREE, &args![base, 0u32, 0x8000u32]);
    let defer = e.mem.u32(DEFER_HEADER);
    let heap = e.mem.u32(CRT_HEAP);
    let data = e.mem.u32(defer.wrapping_add(0x10));
    e.call(HEAP_FREE, &args![heap, 0u32, data]);
    let defer = e.mem.u32(DEFER_HEADER);
    let bytes = e
        .mem
        .u32(HEADER_COUNT)
        .wrapping_mul(HEADER)
        .wrapping_sub(defer)
        .wrapping_add(e.mem.u32(HEADER_LIST))
        .wrapping_sub(HEADER);
    typed_call!(
        FAMILY,
        0x00ec_7230,
        mem::memmove(e, defer, defer.wrapping_add(HEADER), bytes)
    );
    let count = e.mem.u32(HEADER_COUNT).wrapping_sub(1);
    e.mem.set_u32(HEADER_COUNT, count);
    let moved = if header > e.mem.u32(DEFER_HEADER) {
        header.wrapping_sub(HEADER)
    } else {
        header
    };
    let list = e.mem.u32(HEADER_LIST);
    e.mem.set_u32(HEADER_SCAN, list);
    moved
}

// Typed from 00ede263
/// `___sbh_free_block`, cdecl: the region header, the block. A block whose size word (less 1) has
/// bit 0 set is not in use and is left alone. A free block after it is taken off its list and
/// joined; a free block before it likewise, but taken off its list only when the joined size
/// belongs on another one. The block is linked on its list unless it joined a free block that stays
/// on the same one, and gets its size at both ends. When the group's count of used blocks reaches
/// 0, the group kept from before is given up and this one is kept instead.
pub fn sbh_free_block(e: &mut Engine, header: u32, block: u32) {
    let group = Group::of(e, header, block);
    let mut entry = block.wrapping_sub(4);
    let mut size = e.mem.u32(entry).wrapping_sub(1);
    if size & 1 != 0 {
        return;
    }
    let next = size.wrapping_add(entry);
    let next_size = e.mem.u32(next);
    let prev_size = e.mem.u32(entry.wrapping_sub(4));
    if next_size & 1 == 0 {
        group.take(e, next, list_of(next_size));
        size = size.wrapping_add(next_size);
    }
    let mut list = list_of(size);
    let joined_same_list = if prev_size & 1 == 0 {
        entry = entry.wrapping_sub(prev_size);
        let old = list_of(prev_size);
        size = size.wrapping_add(prev_size);
        list = list_of(size);
        if old != list {
            group.take(e, entry, old);
        }
        old == list
    } else {
        false
    };
    if !joined_same_list {
        group.link(e, entry, list);
    }
    set_sizes(e, entry, size);
    let used = e.mem.u32(group.data).wrapping_sub(1);
    e.mem.set_u32(group.data, used);
    if used != 0 {
        return;
    }
    let defer = e.mem.u32(DEFER_HEADER);
    let header = if defer != 0 {
        give_up_deferred(e, defer, header)
    } else {
        header
    };
    e.mem.set_u32(DEFER_HEADER, header);
    e.mem.set_u32(DEFER_GROUP, group.index);
}

// Typed from 00ede579
/// `___sbh_alloc_new_region`, no arguments. A full header list grows by 16 headers (`HeapReAlloc`
/// of `_crtheap`, flags 0; failing answers 0). The next header gets its data (`HeapAlloc` with
/// `HEAP_ZERO_MEMORY`, 0x41c4 bytes) and its 1 MB of address space (`VirtualAlloc(0, 0x100000,
/// MEM_RESERVE, PAGE_READWRITE)`; failing frees the data); either failing answers 0. The header's
/// uncommitted mask becomes all ones, its list masks 0, the count goes up and the data's last group
/// becomes -1. Answers the header.
pub fn sbh_alloc_new_region(e: &mut Engine) -> u32 {
    let size = e.mem.u32(HEADER_SIZE);
    let mut count = e.mem.u32(HEADER_COUNT);
    if count == size {
        let heap = e.mem.u32(CRT_HEAP);
        let list = e.mem.u32(HEADER_LIST);
        let bytes = size.wrapping_add(0x10).wrapping_mul(HEADER);
        let grown = e.call(HEAP_REALLOC, &args![heap, 0u32, list, bytes]).u32();
        if grown == 0 {
            return 0;
        }
        let size = e.mem.u32(HEADER_SIZE).wrapping_add(0x10);
        e.mem.set_u32(HEADER_SIZE, size);
        count = e.mem.u32(HEADER_COUNT);
        e.mem.set_u32(HEADER_LIST, grown);
    }
    let header = count
        .wrapping_mul(HEADER)
        .wrapping_add(e.mem.u32(HEADER_LIST));
    let heap = e.mem.u32(CRT_HEAP);
    let data = e.call(HEAP_ALLOC, &args![heap, 8u32, 0x41c4u32]).u32();
    e.mem.set_u32(header.wrapping_add(0x10), data);
    if data == 0 {
        return 0;
    }
    let base = e
        .call(VIRTUAL_ALLOC, &args![0u32, 0x10_0000u32, 0x2000u32, 4u32])
        .u32();
    e.mem.set_u32(header.wrapping_add(0xc), base);
    if base == 0 {
        let heap = e.mem.u32(CRT_HEAP);
        let data = e.mem.u32(header.wrapping_add(0x10));
        e.call(HEAP_FREE, &args![heap, 0u32, data]);
        return 0;
    }
    e.mem.set_u32(header.wrapping_add(8), u32::MAX);
    e.mem.set_u32(header, 0);
    e.mem.set_u32(header.wrapping_add(4), 0);
    let count = e.mem.u32(HEADER_COUNT).wrapping_add(1);
    e.mem.set_u32(HEADER_COUNT, count);
    let data = e.mem.u32(header.wrapping_add(0x10));
    e.mem.set_u32(data, u32::MAX);
    header
}

/// A used block's size (with the used bit) at its start (`block - 4`) and in its last word.
fn set_used(e: &mut Engine, block: u32, size: u32) {
    let word = size.wrapping_add(1);
    e.mem.set_u32(block.wrapping_sub(4), word);
    e.mem
        .set_u32(block.wrapping_add(size).wrapping_sub(8), word);
}

/// The size a request needs: the size word added, rounded up to 16.
fn needed(size: u32) -> u32 {
    size.wrapping_add(0x17) & !0xf
}

// Typed from 00ede731
/// `___sbh_resize_block`, cdecl: the region header, the block, the new size. Growing (signed
/// compares) needs the block after to be free and big enough together (else 0): it is taken off its
/// list and what is left over, when above 0, becomes a free block after the grown one. Shrinking
/// makes the rest a free block, joined with a free block after it. An equal size changes nothing.
/// The block gets its new size (with the used bit) at both ends; answers 1.
pub fn sbh_resize_block(e: &mut Engine, header: u32, block: u32, new_size: u32) -> u32 {
    let group = Group::of(e, header, block);
    let old = e.mem.u32(block.wrapping_sub(4)).wrapping_sub(1);
    let need = needed(new_size);
    let next = old.wrapping_add(block).wrapping_sub(4);
    let next_size = e.mem.u32(next);
    if signed(need) > signed(old) {
        if next_size & 1 != 0 || signed(need) > signed(next_size.wrapping_add(old)) {
            return 0;
        }
        group.take(e, next, list_of(next_size));
        let rest = next_size.wrapping_add(old.wrapping_sub(need));
        if signed(rest) > 0 {
            let free = block.wrapping_add(need).wrapping_sub(4);
            group.link(e, free, list_of(rest));
            set_sizes(e, free, rest);
        }
        set_used(e, block, need);
        return 1;
    }
    if need == old {
        return 1;
    }
    let mut rest = old.wrapping_sub(need);
    e.mem.set_u32(block.wrapping_sub(4), need.wrapping_add(1));
    let free = block.wrapping_add(need).wrapping_sub(4);
    e.mem.set_u32(free.wrapping_sub(4), need.wrapping_add(1));
    if next_size & 1 == 0 {
        group.take(e, next, list_of(next_size));
        rest = rest.wrapping_add(next_size);
    }
    group.link(e, free, list_of(rest));
    set_sizes(e, free, rest);
    1
}

/// Whether the mask pair at `low_at` and `high_at` has a list the request can take.
fn has_list(e: &Engine, low_at: u32, high_at: u32, masks: (u32, u32)) -> bool {
    (e.mem.u32(high_at) & masks.1) | (e.mem.u32(low_at) & masks.0) != 0
}

/// The first header from `from` up to `to` that `fits`, or `to` when none does (the exe's walk
/// stops at the first header at or past `to`).
fn first_header(e: &Engine, from: u32, to: u32, fits: impl Fn(&Engine, u32) -> bool) -> u32 {
    let mut header = from;
    while header < to && !fits(e, header) {
        header = header.wrapping_add(HEADER);
    }
    header
}

/// The header a request is served from: one with a block on a big enough list, searched from the
/// scan start to the end and then from the list's start; failing that one with an uncommitted group
/// the same two ways, or a new region, which then gets a group committed (its index kept as the
/// region's last group). 0 when there is none.
fn find_header(e: &mut Engine, masks: (u32, u32)) -> u32 {
    let end = e
        .mem
        .u32(HEADER_COUNT)
        .wrapping_mul(HEADER)
        .wrapping_add(e.mem.u32(HEADER_LIST));
    let scan = e.mem.u32(HEADER_SCAN);
    let has_block = |e: &Engine, h: u32| has_list(e, h, h.wrapping_add(4), masks);
    let header = first_header(e, scan, end, has_block);
    if header != end {
        return header;
    }
    let header = first_header(e, e.mem.u32(HEADER_LIST), scan, has_block);
    if header != scan {
        return header;
    }
    let uncommitted = |e: &Engine, h: u32| e.mem.u32(h.wrapping_add(8)) != 0;
    let mut header = first_header(e, header, end, uncommitted);
    if header == end {
        header = first_header(e, e.mem.u32(HEADER_LIST), scan, uncommitted);
        if header == scan {
            header = typed_call!(FAMILY, 0x00ed_e579, sbh_alloc_new_region(e));
            if header == 0 {
                return 0;
            }
        }
    }
    let index = e.call(SBH_ALLOC_NEW_GROUP, &args![header]).u32();
    let data = e.mem.u32(header.wrapping_add(0x10));
    e.mem.set_u32(data, index);
    if e.mem.u32(e.mem.u32(header.wrapping_add(0x10))) == u32::MAX {
        return 0;
    }
    header
}

// Typed from 00edea12
/// `___sbh_alloc_block`, cdecl: the size. The size needed is the size plus the size word, rounded
/// up to 16; its list gives the masks of the lists that hold big enough blocks. The header found
/// (or made) becomes the scan start. The group is the region's last one when it has such a list,
/// else the first that has (the exe's search never ends when none has, as here). The list is the
/// first set bit of the group's masks, the block the first on it. What is left of it stays free at
/// its start (moved to another list when the size left belongs there); the allocated block is the
/// end part, its size with the used bit at both ends. The group's used count goes up; a group that
/// was empty and kept for decommitting is no longer kept. The region's last group becomes this one.
/// Answers the block (after its size word).
pub fn sbh_alloc_block(e: &mut Engine, size: u32) -> u32 {
    let need = needed(size);
    let wanted = (signed(need) >> 4).wrapping_sub(1);
    let masks = if wanted < 0x20 {
        (u32::MAX >> (unsigned(wanted) & 0x1f), u32::MAX)
    } else {
        (0, u32::MAX >> (unsigned(wanted).wrapping_sub(0x20) & 0x1f))
    };
    let header = find_header(e, masks);
    if header == 0 {
        return 0;
    }
    e.mem.set_u32(HEADER_SCAN, header);
    let region = e.mem.u32(header.wrapping_add(0x10));
    let group_has = |e: &Engine, g: u32| {
        let at = region.wrapping_add(g.wrapping_mul(4));
        has_list(e, at.wrapping_add(0x44), at.wrapping_add(0xc4), masks)
    };
    let mut index = e.mem.u32(region);
    if index == u32::MAX || !group_has(e, index) {
        index = 0;
        while !group_has(e, index) {
            index = index.wrapping_add(1);
        }
    }
    let group = Group::at(header, region, index);
    let at = region.wrapping_add(index.wrapping_mul(4));
    let mut bits = e.mem.u32(at.wrapping_add(0x44)) & masks.0;
    let mut list = 0u32;
    if bits == 0 {
        bits = e.mem.u32(at.wrapping_add(0xc4)) & masks.1;
        list = 0x20;
    }
    while signed(bits) >= 0 {
        bits = bits.wrapping_add(bits);
        list = list.wrapping_add(1);
    }
    let block = e.mem.u32(
        group
            .data
            .wrapping_add(list.wrapping_mul(8))
            .wrapping_add(4),
    );
    let rest = e.mem.u32(block).wrapping_sub(need);
    let rest_list = unsigned((signed(rest) >> 4).wrapping_sub(1).min(0x3f));
    if rest_list != list {
        group.take(e, block, list);
        if rest != 0 {
            group.link(e, block, rest_list);
        }
    }
    if rest != 0 {
        set_sizes(e, block, rest);
    }
    let used_block = block.wrapping_add(rest);
    e.mem.set_u32(used_block, need.wrapping_add(1));
    e.mem.set_u32(
        used_block.wrapping_add(need).wrapping_sub(4),
        need.wrapping_add(1),
    );
    let used = e.mem.u32(group.data);
    e.mem.set_u32(group.data, used.wrapping_add(1));
    if used == 0 && header == e.mem.u32(DEFER_HEADER) && index == e.mem.u32(DEFER_GROUP) {
        e.mem.set_u32(DEFER_HEADER, 0);
    }
    e.mem.set_u32(region, index);
    used_block.wrapping_add(4)
}

/// `errno` set to `code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

// Typed from 00ecef9e
/// `_tmpfile_helper` (the shape of `_wfsopen`), cdecl: wide name, wide mode, share flag. A null
/// name or mode, or an empty mode, sets `errno` to `EINVAL`, reports the invalid parameter and
/// answers 0. Otherwise a stream comes from `_getstream` (none: `EMFILE`, 0). An empty name sets
/// `EINVAL` and answers 0; otherwise `_wopenfile(name, mode, share, stream)` answers. Either way
/// the `__finally` block (`00ecf05a`) unlocks the stream.
pub fn tmpfile_helper(e: &mut Engine, name: u32, mode: u32, share: u32) -> u32 {
    if name == 0 || mode == 0 || e.mem.u16(mode) == 0 {
        set_errno(e, EINVAL);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return 0;
    }
    let stream: Ptr = typed_call!(FAMILY, 0x00ed_8501, stream::getstream(e));
    let stream = stream.addr();
    if stream == 0 {
        set_errno(e, EMFILE);
        return 0;
    }
    if e.mem.u16(name) == 0 {
        set_errno(e, EINVAL);
        e.call(TMPFILE_HELPER_FINALLY, &args![stream]);
        return 0;
    }
    let opened = e.call(WOPENFILE, &args![name, mode, share, stream]).u32();
    e.call(TMPFILE_HELPER_FINALLY, &args![stream]);
    opened
}

/// This file's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_e263, sbh_free_block(u32, u32)),
        entry!(0x00ed_e579, sbh_alloc_new_region() -> u32),
        entry!(0x00ed_e731, sbh_resize_block(u32, u32, u32) -> u32),
        entry!(0x00ed_ea12, sbh_alloc_block(u32) -> u32),
        entry!(0x00ec_ef9e, tmpfile_helper(u32, u32, u32) -> u32),
    ]
}
