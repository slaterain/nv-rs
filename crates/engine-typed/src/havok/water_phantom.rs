//! `bhkWaterPhantomCallbackShape`: the three phantom/ray callbacks that forward their event to
//! the object kept at `+0x24` of the world found through the second collidable. Runs on the
//! Havok and main threads; no floats.

use engine_core::{args, Engine};

/// Size of the local block `phantomEnterEvent` and `phantomLeaveEvent` pass on.
const EVENT_BLOCK_SIZE: u32 = 0x80;
/// Per-thread word (`TLS + 0x2b4`) that `castRayWithCollector` sets to 0x10 around its work.
const SCOPE_WORD: u32 = 0x2b4;
/// The shape-type value (at `+0xC` of the first word of the list entry) that
/// `castRayWithCollector` accepts.
const ACCEPTED_SHAPE_KIND: u32 = 0x1b;
/// Reads the hit flag out of the ray-cast result buffer (`00632c60`, `this` = the 0x4C-byte
/// result block, one argument: the address of the byte the cast wrote).
const RESULT_FLAG_ADDRESS: u32 = 0x0063_2c60;
/// Size of the ray-cast result block `castRayWithCollector` builds.
const RAY_RESULT_SIZE: u32 = 0x4c;

/// The object the event is forwarded to: from the second collidable (`other`) take the signed
/// byte at `+0x10` (its owner offset), read the word `+8` of the object at `other + offset`;
/// when that is not 0, the word at `+0x350` of it. Answers 0 when the word is 0.
fn event_world(e: &mut Engine, other: u32) -> u32 {
    let owner_offset = e.mem.i8(other.wrapping_add(0x10)) as i32 as u32;
    let owner_word = e.mem.u32(other.wrapping_add(owner_offset).wrapping_add(8));
    if owner_word == 0 {
        0
    } else {
        e.mem.u32(owner_word.wrapping_add(0x350))
    }
}

/// Runs virtual slot `slot` of the object at `+0x24` of `world` on the event block built from
/// the two collidables.
fn forward_event(e: &mut Engine, world: u32, slot: u32, first: u32, other: u32) {
    let target = e.mem.u32(world.wrapping_add(0x24));
    e.with_stack(EVENT_BLOCK_SIZE, |e, block| {
        e.mem.set_u32(block.addr() + 0x20, first);
        e.mem.set_u32(block.addr() + 0x48, other);
        e.vcall(target, slot, &args![block]);
    });
}

// Typed from 00c9e610
/// `bhkWaterPhantomCallbackShape::phantomEnterEvent` (Xbox PDB): takes three stack words (the
/// third is unused), finds the world object through the second collidable and runs virtual
/// slot 0x1C of the object at `world + 0x24` on the event block.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn phantom_enter_event(e: &mut Engine, _this: u32, first: u32, other: u32, _unused_3: u32) {
    let world = event_world(e, other);
    forward_event(e, world, 0x1c, first, other);
}

// Typed from 00c9e670
/// `bhkWaterPhantomCallbackShape::phantomLeaveEvent` (Xbox PDB): takes two stack words, finds
/// the world object through the second collidable and, when there is one, runs virtual slot
/// 0x20 of the object at `world + 0x24` on the event block. Then, when the byte at
/// `other + 0x18` is 1 and `other + offset` (the signed byte at `other + 0x10`) is not 0 and
/// the word at `+0xC` of it is not 0, clears bit 3 of the word at `+0x10` of that.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn phantom_leave_event(e: &mut Engine, _this: u32, first: u32, other: u32) {
    let world = event_world(e, other);
    if world != 0 {
        forward_event(e, world, 0x20, first, other);
    }
    if e.mem.u8(other.wrapping_add(0x18)) == 1 {
        let owner_offset = e.mem.i8(other.wrapping_add(0x10)) as i32 as u32;
        let owner = other.wrapping_add(owner_offset);
        if owner != 0 {
            let target = e.mem.u32(owner.wrapping_add(0xc));
            if target != 0 {
                let flags = e.mem.u32(target.wrapping_add(0x10));
                e.mem
                    .set_u32(target.wrapping_add(0x10), flags & 0xffff_fff7);
            }
        }
    }
}

// Typed from 00c9e700
/// `bhkWaterPhantomCallbackShape::castRayWithCollector` (Xbox PDB): takes the stack words
/// `(first, other, collector)`. With the allocation-scope word set to 0x10 it reads the list
/// `other + 0xC`; when the list exists, its word at `+8` is not 0, its first word (the entry)
/// is not 0, the entry's word at `+0xC` is 0x1B and its word at `+0x10` (the shape) is not 0,
/// it builds a result block (`+0x10` = 1.0f, `+0x14` = -1, `+0x20` = -1, `+0x40` = 0), runs
/// virtual slot 0x20 of the shape on `(flag byte, first, block)`, reads the flag with
/// `00632c60` on the block and, when it is not 0, runs virtual slot 0 of the collector on
/// `(other, block)`. The scope word is restored at the end.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn cast_ray_with_collector(e: &mut Engine, _this: u32, first: u32, other: u32, collector: u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    let list = e.mem.u32(other.wrapping_add(0xc));
    if list != 0 {
        let entry = e.mem.u32(list);
        let counted = e.mem.u32(list.wrapping_add(8));
        if counted != 0 && entry != 0 && e.mem.u32(entry.wrapping_add(0xc)) == ACCEPTED_SHAPE_KIND {
            let shape = e.mem.u32(entry.wrapping_add(0x10));
            if shape != 0 {
                e.with_stack(RAY_RESULT_SIZE, |e, block| {
                    e.with_stack(4, |e, flag| {
                        e.mem.set_f32(block.addr() + 0x10, 1.0);
                        e.mem.set_u32(block.addr() + 0x14, 0xffff_ffff);
                        e.mem.set_u32(block.addr() + 0x20, 0xffff_ffff);
                        e.mem.set_u32(block.addr() + 0x40, 0);
                        e.vcall(shape, 0x20, &args![flag, first, block]);
                        let hit = e.call(RESULT_FLAG_ADDRESS, &args![block, flag]).u32();
                        if e.mem.u8(hit) != 0 {
                            e.vcall(collector, 0, &args![other, block]);
                        }
                    });
                });
            }
        }
    }
    e.mem.set_u32(word, saved);
}
