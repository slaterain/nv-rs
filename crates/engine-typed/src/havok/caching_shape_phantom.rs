//! `hkpCachingShapePhantom`: the shape phantom that keeps a list of overlapping collidables
//! (8-byte entries `{agent, collidable}` at `+0x160`, count at `+0x164`, capacity word at
//! `+0x168`, changed byte at `+0x16c`) and hands queries to each entry's agent - its type,
//! closest points and penetrations, the list's membership, filter update, position/transform
//! linear casts, the add and remove of an overlapping collidable, content statistics, the
//! constructor and destructor, the internal arrays' release, the deterministic ordering, the
//! clone, the uid sort and the deleting destructor.
//!
//! The vector maths is SSE (`f32` lane by lane); the x87 steps are computed in `f64` and
//! rounded where the exe stores a `float`.

use super::FAMILY;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `hkArrayUtil::_reserveMore` (Xbox PDB, cdecl `(allocator, array, elementSize)`).
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
/// A halving factor stored as a double in the exe image (`01011588`).
const HALF: u32 = 0x0101_1588;
/// A small float constant (`0104da4c`); the code stores it in a local that is overwritten
/// before anything reads it.
const SMALL_FLOAT: u32 = 0x0104_da4c;

/// The phantom's list of overlapping collidables and its changed byte.
const LIST: u32 = 0x160;
const LIST_CHANGED: u32 = 0x16c;

/// The vtable `010d087c` of `hkpCachingShapePhantom`, the vtable `010ccebc` of the
/// `hkpConstraintOwner` object the exe builds on its stack, and the three string labels the
/// statistics function passes.
const PHANTOM_VTABLE: u32 = 0x010d_087c;
const CONSTRAINT_OWNER_VTABLE: u32 = 0x010c_cebc;
const BASE_STATISTICS_LABEL: u32 = 0x0126_902c;
const LABEL_AGENT_PTR: u32 = 0x010d_086c;
const LABEL_AGENTS: u32 = 0x010d_0864;
/// `hkpPhantom::calcContentStatistics` (`00d07cf0`), `hkpPhantom::~hkpPhantom`
/// (`00d08130`), `hkpShapePhantom::deallocateInternalArrays` (`00c9e820`), the
/// `hkpShapePhantom` constructor (`00c9ea40`), `hkStatisticsCollector::getAllocatedSize`
/// (`00d06f80`) and `hkpWorldObject::copyProperties` (`00ca92a0`).
const PHANTOM_CALC_CONTENT_STATISTICS: u32 = 0x00d0_7cf0;
const PHANTOM_DESTRUCTOR: u32 = 0x00d0_8130;
const SHAPE_PHANTOM_DEALLOCATE_INTERNAL_ARRAYS: u32 = 0x00c9_e820;
const SHAPE_PHANTOM_CONSTRUCTOR: u32 = 0x00c9_ea40;
const STATISTICS_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const COPY_PROPERTIES: u32 = 0x00ca_92a0;

fn lane(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}

fn put(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (offset, v) in (0u32..).zip(value) {
        e.mem.set_u32(address + 4 * offset, v.to_bits());
    }
}

// Typed from 00d4c910
/// `hkpCachingShapePhantom::getType` (Xbox PDB): returns 2 (`this` is not used).
pub fn get_type(_e: &mut Engine, _unused_this: Ptr) -> u32 {
    2
}

// Typed from 00d4c920
/// `hkpCachingShapePhantom::getClosestPoints` (Xbox PDB). `this` is ECX; `collector` and
/// `input` are the two stack words. When `input` is zero the record at `[[this + 8] + 0x78]`
/// is used instead. For each entry of the overlapping list from the last to the first it
/// calls the agent's vtable offset `0x10` with `(this + 0x10, collidable, input, collector)`.
pub fn get_closest_points(e: &mut Engine, this: Ptr, collector: Ptr, input: Ptr) {
    let this = this.addr();
    let mut input = input.addr();
    if input == 0 {
        input = e.mem.u32(e.mem.u32(this + 8) + 0x78);
    }
    let mut index = e.mem.u32(this + LIST + 4).wrapping_sub(1);
    while (index as i32) >= 0 {
        let entry = e.mem.u32(this + LIST).wrapping_add(index.wrapping_mul(8));
        let agent = e.mem.u32(entry);
        let collidable = e.mem.u32(entry + 4);
        e.vcall(
            agent,
            0x10,
            &args![this + 0x10, collidable, input, collector],
        );
        index = index.wrapping_sub(1);
    }
}

// Typed from 00d4c980
/// `hkpCachingShapePhantom::getPenetrations` (Xbox PDB). As `getClosestPoints` (`00d4c920`)
/// with the agent's vtable offset `0xc`; after each call the loop ends when the byte at
/// `collector + 4` is non-zero.
pub fn get_penetrations(e: &mut Engine, this: Ptr, collector: Ptr, input: Ptr) {
    let this = this.addr();
    let mut input = input.addr();
    if input == 0 {
        input = e.mem.u32(e.mem.u32(this + 8) + 0x78);
    }
    let mut index = e.mem.u32(this + LIST + 4).wrapping_sub(1);
    while (index as i32) >= 0 {
        let entry = e.mem.u32(this + LIST).wrapping_add(index.wrapping_mul(8));
        let agent = e.mem.u32(entry);
        let collidable = e.mem.u32(entry + 4);
        e.vcall(
            agent,
            0xc,
            &args![this + 0x10, collidable, input, collector],
        );
        if e.mem.u8(collector.addr() + 4) != 0 {
            return;
        }
        index = index.wrapping_sub(1);
    }
}

// Typed from 00d4c9e0
/// `hkpCachingShapePhantom::isOverlappingCollidableAdded` (Xbox PDB). `this` is ECX;
/// `result` is the byte to write: 1 when a list entry holds `collidable` in its second word,
/// 0 otherwise. Answers `result`: the exe leaves it in `EAX` at every `RET`.
pub fn is_overlapping_collidable_added(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    collidable: u32,
) -> Ptr {
    let this = this.addr();
    let count = e.mem.u32(this + LIST + 4) as i32;
    let data = e.mem.u32(this + LIST);
    let found =
        (0..count).any(|index| e.mem.u32(data.wrapping_add(4 + 8 * index as u32)) == collidable);
    e.mem.set_u8(result.addr(), u8::from(found));
    result
}

// Typed from 00d4ca30
/// `hkpCachingShapePhantom::updateShapeCollectionFilter` (Xbox PDB; `this` is ECX, no stack
/// words). It copies the 0x50-byte record at `[[this + 8] + 0x78]` into a local and builds a
/// stack `hkpConstraintOwner` (vtable `010ccebc`, the half-word at +6 set to 1). Then, for
/// each list entry from the first to the last, it calls the agent's vtable offset `0x20`
/// with `(this + 0x10, collidable, record, owner)`.
pub fn update_shape_collection_filter(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(0x70, |e, frame| {
        let owner = frame.addr();
        let record = frame.addr() + 0x20;
        let source = e.mem.u32(e.mem.u32(this + 8) + 0x78);
        for word in 0..0x14 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(record + 4 * word, value);
        }
        e.mem.set_u16(owner + 6, 1);
        e.mem.set_u32(owner, CONSTRAINT_OWNER_VTABLE);
        let mut index = 0u32;
        if (e.mem.u32(this + LIST + 4) as i32) > 0 {
            loop {
                let entry = e.mem.u32(this + LIST).wrapping_add(index.wrapping_mul(8));
                let agent = e.mem.u32(entry);
                let collidable = e.mem.u32(entry + 4);
                e.vcall(agent, 0x20, &args![this + 0x10, collidable, record, owner]);
                index = index.wrapping_add(1);
                if (index as i32) >= (e.mem.u32(this + LIST + 4) as i32) {
                    break;
                }
            }
        }
    });
}

// Typed from 00d4cab0
/// `hkpCachingShapePhantom::setPositionAndLinearCast` (Xbox PDB). `this` is ECX; `from` and
/// `to` point to 16-byte vectors; `arg3` and `arg4` are handed unchanged to every agent.
/// Stores `from` at `this + 0xe0`; asks the object at `this + 0x10` (vtable offset `0x1c`,
/// arguments `this + 0xb0`, the float `0.5 * owner->0x78 record float +8 + to[5]`, a local
/// 32-byte bounding box) for the bounding box, grows it by the displacement `to - from` and
/// passes it to `00d07ec0(this, box)`. It then builds a local cast-input record from the
/// owner's `0x78` record and calls, for each entry of the overlapping list from the last to
/// the first, the agent's vtable offset `0x14` with
/// `(this + 0x10, collidable, record, arg3, arg4)`.
pub fn set_position_and_linear_cast(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    to: Ptr,
    arg3: u32,
    arg4: u32,
) {
    let this = this.addr();
    let (from, to) = (from.addr(), to.addr());
    e.with_stack(0xb0, |e, local| {
        let b = local.addr();
        let start = lane(e, from);
        put(e, this + 0xe0, start);
        let shape_owner = e.mem.u32(this + 8);
        let record = e.mem.u32(shape_owner + 0x78);
        let owner = e.mem.u32(this + 0x10);
        let half = to_float(f64::from(e.mem.f32(record + 8)) * e.mem.f64(HALF));
        let radius = x87_quiet(half + e.mem.f32(to + 0x14));
        e.vcall(owner, 0x1c, &args![this + 0xb0, radius.to_bits(), b + 0x10]);
        let end = lane(e, to);
        let mut delta = [0.0f32; 4];
        let mut low = [0.0f32; 4];
        let mut high = [0.0f32; 4];
        let bounds_min = lane(e, b + 0x10);
        let bounds_max = lane(e, b + 0x20);
        for i in 0..4 {
            delta[i] = end[i] - start[i];
            let zero = 0.0f32;
            let lo = if zero < delta[i] { zero } else { delta[i] };
            let hi = if zero > delta[i] { zero } else { delta[i] };
            low[i] = lo + bounds_min[i];
            high[i] = hi + bounds_max[i];
        }
        put(e, b + 0xa0, delta);
        put(e, b + 0x10, low);
        put(e, b + 0x20, high);
        e.call(0x00d0_7ec0, &args![this, b + 0x10]);
        let small = x87_quiet_bits(e.mem.u32(SMALL_FLOAT));
        e.mem.set_u32(b + 0x90, small);
        e.mem.set_u32(b + 0x34, 0);
        let record = e.mem.u32(e.mem.u32(this + 8) + 0x78);
        for k in 0..6u32 {
            let word = e.mem.u32(record + 4 * k);
            e.mem.set_u32(b + 0x30 + 4 * k, word);
        }
        for (to_offset, from_offset) in [(0x50, 0x20), (0x60, 0x30), (0x70, 0x40)] {
            let block = e.mem.bytes(record + from_offset, 16);
            e.mem.write(b + to_offset, &block);
        }
        let tail = e.mem.u32(record + 0x70);
        put(e, b + 0x80, delta);
        let squares = delta.map(|v| v * v);
        let sum = squares[2] + (squares[1] + squares[0]);
        e.mem.set_u32(b + 0x98, tail);
        let length = sum.sqrt();
        e.mem.set_u32(b + 0x94, x87_quiet_bits(length.to_bits()));
        let z = e.mem.u32(to + 0x14);
        e.mem.set_u32(b + 0x38, x87_quiet_bits(z));
        let w = e.mem.u32(to + 0x10);
        let mut index = e.mem.u32(this + LIST + 4).wrapping_sub(1) as i32;
        e.mem.set_u32(b + 0x90, x87_quiet_bits(w));
        while index >= 0 {
            let entry = e.mem.u32(this + LIST) + (index as u32) * 8;
            let agent = e.mem.u32(entry);
            let collidable = e.mem.u32(entry + 4);
            e.vcall(
                agent,
                0x14,
                &args![this + 0x10, collidable, b + 0x30, arg3, arg4],
            );
            index -= 1;
        }
    });
}

// Typed from 00d4cc50
/// `hkpCachingShapePhantom::setTransformAndLinearCast` (Xbox PDB). `this` is ECX;
/// `transform` points to three 16-byte vectors followed by the position vector at `+0x30`.
/// The three vectors are copied to `this + 0xb0`, `+0xc0` and `+0xd0`, then
/// `setPositionAndLinearCast(this, transform + 0x30, to, arg3, arg4)` (`00d4cab0`) runs.
pub fn set_transform_and_linear_cast(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    to: Ptr,
    arg3: u32,
    arg4: u32,
) {
    for word in 0..12 {
        let value = e.mem.u32(transform.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 0xb0 + 4 * word, value);
    }
    typed_call!(
        FAMILY,
        0x00d4_cab0,
        set_position_and_linear_cast(e, this, Ptr::new(transform.addr() + 0x30), to, arg3, arg4)
    );
}

// Typed from 00d4cca0
/// `hkpCachingShapePhantom::removeOverlappingCollidable` (Xbox PDB; overridable: callers
/// call it with `e.call`). `this` is ECX. Does nothing when the collidable's first word is
/// zero. Otherwise it searches the overlapping list from the last entry down for the
/// collidable; either way it runs `00ca9520(this, collidable, flag)`, where `flag` is the
/// collidable pointer with its low byte replaced by 1 (found) or 0 (not found). When found,
/// it also calls the entry's agent (vtable offset `0x1c`) with a 24-byte local object whose
/// vtable is `010ccebc` and whose 16-bit word at +6 is 1, removes the entry by moving the last
/// entry into its place and sets the list-changed byte.
pub fn remove_overlapping_collidable(e: &mut Engine, this: Ptr, collidable: Ptr) {
    let this = this.addr();
    let c = collidable.addr();
    if e.mem.u32(c) == 0 {
        return;
    }
    let mut index = e.mem.u32(this + LIST + 4).wrapping_sub(1) as i32;
    let mut found = false;
    while index >= 0 {
        let entry = e.mem.u32(this + LIST) + (index as u32) * 8;
        if e.mem.u32(entry + 4) == c {
            found = true;
            break;
        }
        index -= 1;
    }
    if !found {
        e.call(0x00ca_9520, &args![this, c, c & 0xffff_ff00]);
        return;
    }
    e.call(0x00ca_9520, &args![this, c, (c & 0xffff_ff00) | 1]);
    let agent = e.mem.u32(e.mem.u32(this + LIST) + (index as u32) * 8);
    if agent != 0 {
        e.with_stack(0x18, |e, local| {
            e.mem.set_u32(local.addr(), CONSTRAINT_OWNER_VTABLE);
            e.mem.set_u16(local.addr() + 6, 1);
            e.vcall(agent, 0x1c, &args![local]);
        });
    }
    let count = e.mem.u32(this + LIST + 4).wrapping_sub(1);
    e.mem.set_u32(this + LIST + 4, count);
    if count != index as u32 {
        let data = e.mem.u32(this + LIST);
        let last = e.mem.u32(data + count * 8);
        let last_collidable = e.mem.u32(data + count * 8 + 4);
        e.mem.set_u32(data + (index as u32) * 8, last);
        e.mem
            .set_u32(data + (index as u32) * 8 + 4, last_collidable);
    }
    e.mem.set_u8(this + LIST_CHANGED, 1);
}

// Typed from 00d4cd60
/// `hkpCachingShapePhantom::calcContentStatistics` (Xbox PDB; `this` is ECX, `RET 8`: the
/// collector and a second stack word that is never read). The base statistics (`00d07cf0`,
/// `(this, collector, label 0126902c)`) run first. When the list's capacity word is
/// non-negative or the collector's byte at `+0x10` is set, the list is reported: collector
/// vtable offset `0x14` with `(3, "AgentPtr", data, count * 8, allocated size)`, the size
/// coming from `00d06f80(data, capacity * 8)`. Then, between the collector's offsets `0x18`
/// (`"agents"`) and `0x1c`, offset `0xc` is called with `(0, agent, 0)` for every entry.
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, _unused_2: u32) {
    let this = this.addr();
    let collector = collector.addr();
    e.call(
        PHANTOM_CALC_CONTENT_STATISTICS,
        &args![this, collector, BASE_STATISTICS_LABEL],
    );
    let capacity = e.mem.u32(this + LIST + 8);
    if (capacity as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.mem.u32(this + LIST);
        let allocated = e
            .call(
                STATISTICS_ALLOCATED_SIZE,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(8)],
            )
            .u32();
        let data = e.mem.u32(this + LIST);
        let used = e.mem.u32(this + LIST + 4).wrapping_mul(8);
        e.vcall(
            collector,
            0x14,
            &args![3u32, LABEL_AGENT_PTR, data, used, allocated],
        );
    }
    e.vcall(collector, 0x18, &args![LABEL_AGENTS]);
    let mut index = 0u32;
    if (e.mem.u32(this + LIST + 4) as i32) > 0 {
        loop {
            let agent = e
                .mem
                .u32(e.mem.u32(this + LIST).wrapping_add(index.wrapping_mul(8)));
            e.vcall(collector, 0xc, &args![0u32, agent, 0u32]);
            index = index.wrapping_add(1);
            if (index as i32) >= (e.mem.u32(this + LIST + 4) as i32) {
                break;
            }
        }
    }
    e.vcall(collector, 0x1c, &args![]);
}

// Typed from 00d4ce10
/// The constructor of `hkpCachingShapePhantom` (no engine-map name; `RET 0xC`). It runs the
/// `hkpShapePhantom` constructor (`00c9ea40`, `this` then `shape` and `transform`), sets the
/// vtable `010d087c`, empties the list (data 0, count 0, capacity word `0x80000000`), clears
/// the list-changed byte, stores `user_word` at `+0x2c` and returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, shape: u32, transform: u32, user_word: u32) -> Ptr {
    let address = this.addr();
    e.call(SHAPE_PHANTOM_CONSTRUCTOR, &args![address, shape, transform]);
    e.mem.set_u32(address, PHANTOM_VTABLE);
    e.mem.set_u32(address + LIST, 0);
    e.mem.set_u32(address + LIST + 4, 0);
    e.mem.set_u32(address + LIST + 8, 0x8000_0000);
    e.mem.set_u8(address + LIST_CHANGED, 0);
    e.mem.set_u32(address + 0x2c, user_word);
    this
}

/// Frees the list's heap storage: the count is cleared and, when the capacity word is
/// non-negative, the data goes back to the memory router's allocator (offset `0x10`,
/// `capacity * 8` bytes).
fn free_list_storage(e: &mut Engine, this: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(this + LIST + 8);
    e.mem.set_u32(this + LIST + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(this + LIST);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
}

// Typed from 00d4ce60
/// `hkpCachingShapePhantom::~hkpCachingShapePhantom` (Xbox PDB; `this` is ECX). It sets the
/// vtable `010d087c`, calls the vtable offset `0x1c` of every list entry's agent from the last
/// to the first with a stack `hkpConstraintOwner` (vtable `010ccebc`, half-word at +6 = 1),
/// empties the list, frees its heap storage through the memory router's allocator, resets it
/// to the inline empty state (`0x80000000`) and finishes with `hkpPhantom::~hkpPhantom`
/// (`00d08130`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut index = e.mem.u32(this + LIST + 4).wrapping_sub(1);
    e.mem.set_u32(this, PHANTOM_VTABLE);
    e.with_stack(0x18, |e, owner| {
        let owner = owner.addr();
        e.mem.set_u16(owner + 6, 1);
        e.mem.set_u32(owner, CONSTRAINT_OWNER_VTABLE);
        while (index as i32) >= 0 {
            let agent = e
                .mem
                .u32(e.mem.u32(this + LIST).wrapping_add(index.wrapping_mul(8)));
            e.vcall(agent, 0x1c, &args![owner]);
            index = index.wrapping_sub(1);
        }
    });
    e.mem.set_u32(this + LIST + 4, 0);
    free_list_storage(e, this);
    e.mem.set_u32(this + LIST, 0);
    e.mem.set_u32(this + LIST + 8, 0x8000_0000);
    e.call(PHANTOM_DESTRUCTOR, &args![this]);
}

// Typed from 00d4cf10
/// `hkpCachingShapePhantom::addOverlappingCollidable` (Xbox PDB; overridable: callers call
/// it with `e.call`). `this` is ECX. Does nothing when the collidable's first word is zero or
/// when `00ca94c0(this, collidable)` returns non-zero. Otherwise it appends a slot to the
/// overlapping list (`_reserveMore` with 8-byte elements when the count equals the capacity),
/// copies the owner's `0x78` record (80 bytes) into a local, lets `00cfa7d0(local, record)`
/// set it up, picks the agent-creation function from the table and calls it as
/// `(this + 0x10, collidable, local, 0)`, storing its result and the collidable in the new
/// slot. Sets the list-changed byte and frees a 0x200-byte block (through the allocator's
/// vtable offset 8) if the local's word at `+0x84` ends up non-zero.
pub fn add_overlapping_collidable(e: &mut Engine, this: Ptr, collidable: Ptr) {
    let this = this.addr();
    let c = collidable.addr();
    if e.mem.u32(c) == 0 {
        return;
    }
    if e.call(0x00ca_94c0, &args![this, c]).u32() != 0 {
        return;
    }
    let list = this + LIST;
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let capacity = e.mem.u32(list + 8) & 0x3fff_ffff;
    if e.mem.u32(list + 4) == capacity {
        let heap = e.mem.u32(router + 0x10);
        e.call(ARRAY_RESERVE_MORE, &args![heap, list, 8u32]);
    }
    let count = e.mem.u32(list + 4);
    let slot = e.mem.u32(list) + count * 8;
    e.mem.set_u32(list + 4, count + 1);
    let record = e.mem.u32(e.mem.u32(this + 8) + 0x78);
    e.with_stack(0xa0, |e, local| {
        let b = local.addr();
        let words = e.mem.bytes(record, 0x50);
        e.mem.write(b + 0x20, &words);
        e.call(0x00cf_a7d0, &args![b + 0x20, record]);
        let table = e.mem.u32(b + 0x20);
        e.mem.set_u32(b + 0x34, 0);
        let first = e.mem.u32(c);
        let other = e.mem.u32(this + 0x10);
        e.mem.set_u32(b + 0x80, table.wrapping_add(0x1c60));
        let row = e.mem.u32(other + 0xc) << 5;
        let column = e.mem.u32(first + 0xc);
        let index = u32::from(
            e.mem.u8(table
                .wrapping_add(0x1a0)
                .wrapping_add(row)
                .wrapping_add(column)),
        );
        let function = e
            .mem
            .u32(table.wrapping_add(index * 20).wrapping_add(0x9a0));
        let agent = e
            .call(function, &args![this + 0x10, c, b + 0x20, 0u32])
            .u32();
        e.mem.set_u32(slot, agent);
        e.mem.set_u32(slot + 4, c);
        e.mem.set_u8(this + LIST_CHANGED, 1);
        let buffer = e.mem.u32(b + 0x84);
        if buffer != 0 {
            let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![buffer, 0x200u32]);
        }
    });
}

// Typed from 00d4d030
/// `hkpCachingShapePhantom::deallocateInternalArrays` (Xbox PDB; `this` is ECX). When the
/// list is empty its heap storage is freed and it is reset to the inline empty state; then
/// `hkpShapePhantom::deallocateInternalArrays` (`00c9e820`) runs.
pub fn deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if e.mem.u32(this + LIST + 4) == 0 {
        free_list_storage(e, this);
        e.mem.set_u32(this + LIST, 0);
        e.mem.set_u32(this + LIST + 8, 0x8000_0000);
    }
    e.call(SHAPE_PHANTOM_DEALLOCATE_INTERNAL_ARRAYS, &args![this]);
}

// Typed from 00d4d090
/// `hkpCachingShapePhantom::ensureDeterministicOrder` (Xbox PDB; `this` is ECX). When the
/// list-changed byte is set, a list of more than one entry is sorted by the uid at `+0x14` of
/// each entry's collidable (`00d4d250`; the fourth word is the empty comparison object,
/// which the exe fills with `this` and its low byte cleared), and the byte is cleared.
pub fn ensure_deterministic_order(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if e.mem.u8(this + LIST_CHANGED) != 0 {
        let count = e.mem.u32(this + LIST + 4) as i32;
        if count > 1 {
            let data = e.mem.u32(this + LIST);
            typed_call!(
                FAMILY,
                0x00d4_d250,
                quick_sort_recursive_order_by_uid(
                    e,
                    data,
                    0,
                    count.wrapping_sub(1),
                    this & 0xffff_ff00,
                )
            );
        }
        e.mem.set_u8(this + LIST_CHANGED, 0);
    }
}

/// Makes the clone's word array at `offset` (data, count, capacity word) as large as the
/// original's and copies it.
fn copy_word_array(e: &mut Engine, clone: u32, original: u32, offset: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(clone + offset + 8);
    let capacity = capacity_word & 0x3fff_ffff;
    if (capacity as i32) < (e.mem.u32(original + offset + 4) as i32) {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(clone + offset);
            e.vcall(allocator, 0x10, &args![data, capacity.wrapping_mul(4)]);
        }
        let bytes = e.mem.u32(original + offset + 4).wrapping_mul(4);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![slot]).u32();
            e.mem.set_u32(clone + offset, block);
            let granted = e.mem.u32(slot.addr()) as i32;
            let rounded = granted.wrapping_add((granted >> 31) & 3);
            e.mem.set_u32(clone + offset + 8, (rounded >> 2) as u32);
        });
    }
    let count = e.mem.u32(original + offset + 4);
    e.mem.set_u32(clone + offset + 4, count);
    let destination = e.mem.u32(clone + offset);
    let source = e.mem.u32(original + offset);
    for word in 0..count as i32 {
        let value = e.mem.u32(source.wrapping_add(4 * word as u32));
        e.mem
            .set_u32(destination.wrapping_add(4 * word as u32), value);
    }
}

// Typed from 00d4d0d0
/// `hkpCachingShapePhantom::clone` (Xbox PDB; `this` is ECX). It takes 0x170 bytes from the
/// memory router's allocator (offset 4), stores the size 0x170 in the half-word at +4, builds
/// the copy with the constructor `00d4ce10` from the word at `+0x10`, `this + 0xb0` and the
/// word at `+0x2c`, copies the two word arrays at `+0x8c` and `+0x98` (`copy_word_array`),
/// lets `hkpWorldObject::copyProperties` (`00ca92a0`, `(copy, this)`) run and returns the copy.
pub fn clone_phantom(e: &mut Engine, this: Ptr) -> Ptr {
    let this = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x170u32]).u32();
    e.mem.set_u16(block + 4, 0x170);
    let shape = e.mem.u32(this + 0x10);
    let user_word = e.mem.u32(this + 0x2c);
    let copy = typed_call!(
        FAMILY,
        0x00d4_ce10,
        construct(e, Ptr::new(block), shape, this + 0xb0, user_word)
    )
    .addr();
    copy_word_array(e, copy, this, 0x8c);
    copy_word_array(e, copy, this, 0x98);
    e.call(COPY_PROPERTIES, &args![copy, this]);
    Ptr::new(copy)
}

// Typed from 00d4d250
/// `hkAlgorithm::quickSortRecursive<hkpCachingShapePhantom::hkpCollisionDetail,
/// hkpCachingShapePhantom::OrderByUid>` (Xbox PDB; cdecl, four words). It sorts the 8-byte
/// entries (agent, collidable) at `array` from `low` to `high` (inclusive, signed indices) by
/// the unsigned uid at `+0x14` of the entry's collidable (the second word), by Hoare
/// partitioning around the middle entry (its collidable word kept and its uid re-read on
/// each pass), recursing on the lower part and looping on the upper one. The fourth word is
/// the comparison object and is only handed on to the recursion.
#[allow(clippy::only_used_in_recursion)] // the comparison object is part of the exe's ABI
pub fn quick_sort_recursive_order_by_uid(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    comparator: u32,
) {
    let entry = |index: i32| array.wrapping_add((index as u32).wrapping_mul(8));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = e.mem.u32(entry(middle) + 4);
        let mut i = low;
        let mut j = high;
        loop {
            let pivot_uid = e.mem.u32(pivot.wrapping_add(0x14));
            while e.mem.u32(e.mem.u32(entry(i) + 4).wrapping_add(0x14)) < pivot_uid {
                i = i.wrapping_add(1);
            }
            while pivot_uid < e.mem.u32(e.mem.u32(entry(j) + 4).wrapping_add(0x14)) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                for word in [0, 4] {
                    let from_i = e.mem.u32(entry(i) + word);
                    let from_j = e.mem.u32(entry(j) + word);
                    e.mem.set_u32(entry(j) + word, from_i);
                    e.mem.set_u32(entry(i) + word, from_j);
                }
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if low < j {
            quick_sort_recursive_order_by_uid(e, array, low, j, comparator);
        }
        if i < high {
            low = i;
        } else {
            return;
        }
    }
}

// Typed from 00d4d310
/// Deleting destructor: runs the base destructor (`0x00d4_ce60`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_ce60, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
