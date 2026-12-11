//! `hkpBvTreeAgent`: the collision agent between a body and a bounding-volume tree - its
//! cleanup, time invalidation and warp, the box query and linear cast, the shape collection
//! filter update, content statistics, the constructor and the create functions, the entry
//! reconciliation against the tree's shape keys, the per-pair `processCollision`, the static
//! queries and linear cast, the dispatcher registration and the virtual forwards.
//!
//! The agent holds an array of 12-byte entries (key, a word, agent) at `+0xC` (count `+0x10`,
//! capacity word `+0x14`), the two bodies at `+0`/`+4`, the input at `+0xC` and the two cached
//! box vectors at `+0x20`/`+0x30`. The vector maths is SSE (`f32` lane by lane); the x87
//! chains are computed in `f64` and rounded where the exe stores a `float`.

use super::agents;
use super::sdk;
use super::FAMILY;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet};
use engine_core::{args, typed_call, Engine};

/// `hkTransform::setMulInverseMul` (`this` = result, `(a, b)`).
const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
/// `004b4ab0` (`this` = a vector result, `(body motion, input + 0x50)`) produces the sweep
/// displacement.
const SWEEP_DISPLACEMENT: u32 = 0x004b_4ab0;
/// Timer labels: `"LtBvTree"`, `"StQueryTree"`, `"StNarrowPhase"` and the end label.
const LABEL_BV_TREE: u32 = 0x010c_ea04;
const LABEL_QUERY_TREE: u32 = 0x010c_e7e0;
const LABEL_NARROW_PHASE: u32 = 0x010c_e9f4;
const LABEL_END: u32 = 0x0107_6f38;
/// `hkpNullAgent::getNullAgent` (no arguments).
const NULL_AGENT: u32 = 0x00d1_07a0;
/// `hkArrayUtil::_reserve` (`00c908c0`), `hkMemUtil::memMove` (`00d2cc70`), the unsigned
/// word sort (`00d2da70`), the out-of-memory state setter (`00d88040`) and
/// `hkStatisticsCollector::getAllocatedSize` (`00d06f80`).
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const MEM_MOVE: u32 = 0x00d2_cc70;
const QUICK_SORT: u32 = 0x00d2_da70;
const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;
const STATISTICS_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
/// `hkpCollisionDispatcher` agent registration.
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
/// The byte that turns on the cached box of the agent and the byte that selects the linear
/// key merge over the sorted one.
const CACHED_BOX_FLAG: u32 = 0x011b_4284;
const LINEAR_MERGE_FLAG: u32 = 0x0126_8ad4;
/// The `double` 0.5, the two `float` constants that grow the cached box and the 16-byte sign
/// mask.
const HALF_F64: u32 = 0x0101_1588;
const GROWTH_FACTOR: u32 = 0x0102_31a8;
const SWEEP_FACTOR: u32 = 0x0104_a494;
const SIGN_MASK: u32 = 0x010c_44d0;
/// The `float` broadcast into the agent's two cached boxes, its vtable and the two statistics
/// labels.
const BOX_RESET_VALUE: u32 = 0x0104_da48;
const AGENT_VTABLE: u32 = 0x010c_e8f4;
const LABEL_AGENT_PTRS: u32 = 0x010c_e9ac;
const LABEL_AGENT: u32 = 0x010c_e9a4;

/// Four lanes of a vector register.
type Lanes = [f32; 4];

fn load4(e: &Engine, addr: u32) -> Lanes {
    sdk::load4(e, addr)
}

fn store4(e: &mut Engine, addr: u32, lanes: Lanes) {
    sdk::store4(e, addr, lanes);
}

/// `MAXPS dest, src` in all four lanes.
fn max4(dest: Lanes, src: Lanes) -> Lanes {
    sdk::max4(dest, src)
}

/// `MINPS dest, src` in all four lanes.
fn min4(dest: Lanes, src: Lanes) -> Lanes {
    sdk::min4(dest, src)
}

fn add4(a: Lanes, b: Lanes) -> Lanes {
    sdk::add4(a, b)
}

fn sub4(a: Lanes, b: Lanes) -> Lanes {
    sdk::sub4(a, b)
}

fn mul4(a: Lanes, b: Lanes) -> Lanes {
    sdk::mul4(a, b)
}

/// The compiler's matrix-times-vector sequence on the three rows of a motion state: lane `i`
/// (0 to 2) is `(row_i.y * v.y + v.x * row_i.x) + v.z * row_i.z`; lane 3 uses the third row's
/// `w`, `y` and `w`, as the shuffles of the exe leave it.
fn rows_times(rows: [Lanes; 3], v: Lanes) -> Lanes {
    let [r0, r1, r2] = rows;
    [
        (r0[1] * v[1] + v[0] * r0[0]) + v[2] * r0[2],
        (r1[1] * v[1] + v[0] * r1[0]) + v[2] * r1[2],
        (r2[1] * v[1] + v[0] * r2[0]) + v[2] * r2[2],
        (r2[3] * v[1] + v[0] * r2[1]) + v[2] * r2[3],
    ]
}

/// The three rows (16-byte vectors) at the start of a motion state.
fn rows_of(e: &Engine, state: u32) -> [Lanes; 3] {
    [
        load4(e, state),
        load4(e, state + 0x10),
        load4(e, state + 0x20),
    ]
}

/// What the agent functions share: the two bodies, the dispatcher input, the shape container
/// of the second body and a scratch block of 0x220 bytes: the filter's answer byte at +0, the
/// 16-byte body record `(shape, key, motion, second)` at +0x10 and the buffer for one child
/// shape at +0x20.
struct AgentContext {
    first: Ptr,
    second: Ptr,
    input: Ptr,
    container: u32,
    scratch: u32,
}

/// Gets the child shape for `key` from the container (slot 0x14 with the scratch buffer) and
/// writes the body record `(shape, key, second's motion, second)`; returns the shape.
fn child_record(e: &mut Engine, ctx: &AgentContext, key: u32) -> u32 {
    let shape = e
        .vcall(ctx.container, 0x14, &args![key, ctx.scratch + 0x20])
        .u32();
    let record = ctx.scratch + 0x10;
    e.mem.set_u32(record, shape);
    e.mem.set_u32(record + 4, key);
    e.mem.set_u32(record + 8, e.mem.u32(ctx.second.addr() + 8));
    e.mem.set_u32(record + 0xc, ctx.second.addr());
    shape
}

/// Asks the filter (the object at `*(input + 0xC) + 0xC`, vtable slot 4, with the scratch
/// answer byte, the input, both bodies, the container and the key) whether the pair collides.
fn filter_enabled(e: &mut Engine, ctx: &AgentContext, key: u32) -> bool {
    let filter = e.mem.u32(ctx.input.addr() + 0xc) + 0xc;
    let answer = e
        .vcall(
            filter,
            4,
            &args![
                ctx.scratch,
                ctx.input,
                ctx.first,
                ctx.second,
                ctx.container,
                key
            ],
        )
        .u32();
    e.mem.u8(answer) != 0
}

/// Calls the agent create function the dispatcher (`*input`) holds at `0x9A0 + 0x14 * kind`,
/// `kind` being the byte at `(first's shape word +0xC) * 0x20 + table + shape data (+0xC)`
/// where the table is at `+0x5A0` of the dispatcher when `input + 0x14` is non-zero and at
/// `+0x1A0` otherwise. It receives `(first, body record, input, owner word)`.
fn create_from_dispatcher(e: &mut Engine, ctx: &AgentContext, shape: u32, owner_word: u32) -> u32 {
    let input = ctx.input.addr();
    let dispatcher = e.mem.u32(input);
    let first_shape_word = e.mem.u32(e.mem.u32(ctx.first.addr()) + 0xc);
    let table = dispatcher
        + if e.mem.u32(input + 0x14) != 0 {
            0x5a0
        } else {
            0x1a0
        };
    let shape_data = e.mem.u32(shape + 0xc);
    let kind = e.mem.u8((first_shape_word << 5)
        .wrapping_add(table)
        .wrapping_add(shape_data));
    let function = e.mem.u32(dispatcher + 0x9a0 + u32::from(kind) * 0x14);
    e.call(
        function,
        &args![ctx.first, ctx.scratch + 0x10, ctx.input, owner_word],
    )
    .u32()
}

/// The agent for one key: the child record, then the filter; the create function when the
/// filter allows the pair, the null agent otherwise.
fn make_agent(e: &mut Engine, ctx: &AgentContext, key: u32, owner_word: u32) -> u32 {
    let shape = child_record(e, ctx, key);
    if filter_enabled(e, ctx, key) {
        create_from_dispatcher(e, ctx, shape, owner_word)
    } else {
        e.call(NULL_AGENT, &args![]).u32()
    }
}

/// Frees the heap storage of a key array (data +0, size +4, capacity +8) the exe built on its
/// stack: the size is cleared, and the data freed through the allocator's slot 0x10 (4 bytes a
/// key) when the capacity word's top bit says the storage is on the heap.
fn free_key_array(e: &mut Engine, keys: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(keys + 8);
    e.mem.set_u32(keys + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(keys);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
}

/// The first half of the linear merge of the agent entries of `this` against the sorted keys:
/// an entry whose key is not found in the keys has its agent destroyed (slot 0x1C with
/// `destroy_word`) and is removed by shifting the later entries down.
fn remove_unmatched_agents(e: &mut Engine, this: u32, destroy_word: u32, keys: u32) {
    let keys_begin = e.mem.u32(keys);
    let keys_end = keys_begin.wrapping_add(e.mem.u32(keys + 4).wrapping_mul(4));
    let mut entry = e.mem.u32(this + 0xc);
    let mut entries_end = entry.wrapping_add(e.mem.u32(this + 0x10).wrapping_mul(12));
    let mut cursor = keys_begin;
    while entry != entries_end {
        if cursor != keys_end && e.mem.u32(entry) == e.mem.u32(cursor) {
            cursor += 4;
        } else {
            let wanted = e.mem.u32(entry);
            cursor = keys_begin;
            let mut found = false;
            while cursor != keys_end {
                if e.mem.u32(cursor) == wanted {
                    cursor += 4;
                    found = true;
                    break;
                }
                cursor += 4;
            }
            if !found {
                let agent = e.mem.u32(entry + 8);
                e.vcall(agent, 0x1c, &args![destroy_word]);
                let data = e.mem.u32(this + 0xc);
                let count = e.mem.u32(this + 0x10).wrapping_sub(1);
                e.mem.set_u32(this + 0x10, count);
                let index = (entry.wrapping_sub(data) as i32).wrapping_div(12);
                let bytes = count.wrapping_sub(index as u32).wrapping_mul(12) as i32;
                let destination = data.wrapping_add((index as u32).wrapping_mul(12));
                if bytes > 0 {
                    let words = ((bytes as u32 - 1) >> 2) + 1;
                    for word in 0..words {
                        let value = e.mem.u32(destination + 12 + 4 * word);
                        e.mem.set_u32(destination + 4 * word, value);
                    }
                }
                entry = entry.wrapping_sub(12);
                entries_end = entries_end.wrapping_sub(12);
            }
        }
        entry = entry.wrapping_add(12);
    }
}

/// The second half of the linear merge: when the entry count differs from the key count, each
/// key without an entry at its position gets one inserted there (the array grows through
/// `_reserve` when its capacity is short, the tail moves up by `memMove`) holding the key and
/// the agent made for it.
fn insert_missing_agents(
    e: &mut Engine,
    this: u32,
    ctx: &AgentContext,
    owner_word: u32,
    keys: u32,
) {
    let keys_begin = e.mem.u32(keys);
    let key_count = e.mem.u32(keys + 4);
    let count = e.mem.u32(this + 0x10);
    if key_count == count {
        return;
    }
    let mut slot = e.mem.u32(this + 0xc);
    let mut entries_end = slot.wrapping_add(count.wrapping_mul(12));
    let keys_end = keys_begin.wrapping_add(key_count.wrapping_mul(4));
    let mut key_cursor = keys_begin;
    if key_cursor == keys_end {
        return;
    }
    loop {
        if slot == entries_end || e.mem.u32(slot) != e.mem.u32(key_cursor) {
            let index = (key_cursor.wrapping_sub(keys_begin) as i32 >> 2) as u32;
            let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let old_count = e.mem.u32(this + 0x10);
            let new_count = old_count.wrapping_add(1);
            let moved = old_count.wrapping_sub(index);
            let capacity = e.mem.u32(this + 0x14) & 0x3fff_ffff;
            if (capacity as i32) < (new_count as i32) {
                let doubled = capacity.wrapping_add(capacity);
                let wanted = if (new_count as i32) < (doubled as i32) {
                    doubled
                } else {
                    new_count
                };
                e.call(ARRAY_RESERVE, &args![allocator, this + 0xc, wanted, 12u32]);
            }
            let source = e.mem.u32(this + 0xc).wrapping_add(index.wrapping_mul(12));
            e.call(
                MEM_MOVE,
                &args![source.wrapping_add(12), source, moved.wrapping_mul(12)],
            );
            e.mem.set_u32(this + 0x10, new_count);
            slot = e.mem.u32(this + 0xc).wrapping_add(index.wrapping_mul(12));
            let key = e.mem.u32(key_cursor);
            let agent = make_agent(e, ctx, key, owner_word);
            e.mem.set_u32(slot + 8, agent);
            e.mem.set_u32(slot, e.mem.u32(key_cursor));
            entries_end = e
                .mem
                .u32(this + 0xc)
                .wrapping_add(e.mem.u32(this + 0x10).wrapping_mul(12));
        }
        key_cursor += 4;
        slot = slot.wrapping_add(12);
        if key_cursor == keys_end {
            break;
        }
    }
}

/// The merge of the agent entries against the sorted keys when the linear merge flag is off:
/// the keys are sorted (`quickSort` when there is more than one), then walked together with
/// the entries into a temporary array taken from the memory router's stack (a key equal to an
/// entry's keeps the entry, a smaller key gets a new agent, a larger one destroys the entry's
/// agent when it has one; keys left over get new agents, entries left over are destroyed),
/// and the temporary array is copied back into the entry array of `this`.
fn merge_sorted_agents(
    e: &mut Engine,
    this: u32,
    ctx: &AgentContext,
    destroy_word: u32,
    owner_word: u32,
    keys: u32,
) {
    let key_count = e.mem.u32(keys + 4);
    if (key_count as i32) > 1 {
        let keys_data = e.mem.u32(keys);
        e.call(
            QUICK_SORT,
            &args![keys_data, 0u32, key_count.wrapping_sub(1), 0u32],
        );
    }
    let key_count = e.mem.u32(keys + 4);
    let entries_begin = e.mem.u32(this + 0xc);
    let entries_end = entries_begin.wrapping_add(e.mem.u32(this + 0x10).wrapping_mul(12));
    let keys_begin = e.mem.u32(keys);
    let keys_end = keys_begin.wrapping_add(key_count.wrapping_mul(4));
    // The temporary array: data, size and capacity words.
    e.with_stack(12, |e, temp| {
        let temp = temp.addr();
        e.mem.set_u32(temp + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let bump = e.mem.u32(router);
        e.mem.set_u32(
            router,
            (key_count.wrapping_mul(12).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(bump),
        );
        e.mem.set_u32(temp + 8, key_count | 0x8000_0000);
        let key_count = e.mem.u32(keys + 4);
        e.mem.set_u32(temp, bump);
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(temp + 8) & 0x3fff_ffff;
        if (capacity as i32) < (key_count as i32) {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (key_count as i32) < (doubled as i32) {
                doubled
            } else {
                key_count
            };
            e.call(ARRAY_RESERVE, &args![allocator, temp, wanted, 12u32]);
        }
        e.mem.set_u32(temp + 4, key_count);
        let mut out = e.mem.u32(temp);
        let mut old = entries_begin;
        let mut key_cursor = keys_begin;
        if old != entries_end {
            loop {
                if key_cursor == keys_end {
                    while old != entries_end {
                        let agent = e.mem.u32(old + 8);
                        if agent != 0 {
                            e.vcall(agent, 0x1c, &args![destroy_word]);
                        }
                        old = old.wrapping_add(12);
                    }
                    break;
                }
                let key = e.mem.u32(key_cursor);
                let old_key = e.mem.u32(old);
                if key == old_key {
                    e.mem.set_u32(out, old_key);
                    e.mem.set_u32(out + 4, e.mem.u32(old + 4));
                    e.mem.set_u32(out + 8, e.mem.u32(old + 8));
                    out = out.wrapping_add(12);
                    old = old.wrapping_add(12);
                    key_cursor += 4;
                } else if key < old_key {
                    let agent = make_agent(e, ctx, key, owner_word);
                    e.mem.set_u32(out + 8, agent);
                    e.mem.set_u32(out, e.mem.u32(key_cursor));
                    out = out.wrapping_add(12);
                    key_cursor += 4;
                } else {
                    let agent = e.mem.u32(old + 8);
                    if agent != 0 {
                        e.vcall(agent, 0x1c, &args![destroy_word]);
                    }
                    old = old.wrapping_add(12);
                }
                if old == entries_end {
                    break;
                }
            }
        }
        while key_cursor != keys_end {
            let key = e.mem.u32(key_cursor);
            let agent = make_agent(e, ctx, key, owner_word);
            e.mem.set_u32(out + 8, agent);
            e.mem.set_u32(out, e.mem.u32(key_cursor));
            key_cursor += 4;
            out = out.wrapping_add(12);
        }

        // Copy the temporary array back into the agent entries.
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let new_count = e.mem.u32(temp + 4);
        let old_count = e.mem.u32(this + 0x10);
        let kept = if (new_count as i32) > (old_count as i32) {
            old_count
        } else {
            new_count
        };
        let capacity = e.mem.u32(this + 0x14) & 0x3fff_ffff;
        if (capacity as i32) < (new_count as i32) {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (new_count as i32) >= (doubled as i32) {
                new_count
            } else {
                doubled
            };
            e.call(ARRAY_RESERVE, &args![allocator, this + 0xc, wanted, 12u32]);
        }
        let data = e.mem.u32(this + 0xc);
        let temp_data = e.mem.u32(temp);
        if (kept as i32) > 0 {
            for index in 0..kept {
                for word in 0..3u32 {
                    let value = e.mem.u32(temp_data.wrapping_add(index * 12 + 4 * word));
                    e.mem
                        .set_u32(data.wrapping_add(index * 12 + 4 * word), value);
                }
            }
        }
        let mut source = e.mem.u32(temp).wrapping_add(kept.wrapping_mul(12));
        let mut destination = e.mem.u32(this + 0xc).wrapping_add(kept.wrapping_mul(12));
        let mut remaining = (new_count as i32).wrapping_sub(kept as i32);
        while remaining > 0 {
            // The compiler's placement-new test of the destination.
            if destination != 0 {
                for word in 0..3u32 {
                    let value = e.mem.u32(source + 4 * word);
                    e.mem.set_u32(destination + 4 * word, value);
                }
            }
            source = source.wrapping_add(12);
            destination = destination.wrapping_add(12);
            remaining -= 1;
        }
        e.mem.set_u32(this + 0x10, new_count);
        if bump == e.mem.u32(temp) {
            e.mem.set_u32(temp + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        e.mem.set_u32(router, bump);
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(temp + 8);
        e.mem.set_u32(temp + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(temp);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(12)],
            );
        }
    });
}

/// Brings the agent entries of `this` in line with the keys the second body's shape returned:
/// the linear merge (removal, then insertion) when the byte at `01268ad4` is set, the sorted
/// merge otherwise. `owner_word` is the word at `this + 8`, read before.
fn reconcile_agents(e: &mut Engine, this: u32, ctx: &AgentContext, destroy_word: u32, keys: u32) {
    let owner_word = e.mem.u32(this + 8);
    if e.mem.u8(LINEAR_MERGE_FLAG) != 0 {
        remove_unmatched_agents(e, this, destroy_word, keys);
        insert_missing_agents(e, this, ctx, owner_word, keys);
    } else {
        merge_sorted_agents(e, this, ctx, destroy_word, owner_word, keys);
    }
}

// Typed from 00d2f550
/// `hkpBvTreeAgent::cleanup` (Xbox PDB): calls slot 0x1C of every child agent in the entry
/// array that has one with the argument, then destroys the agent itself (slot 0 with the
/// delete flag 1).
pub fn cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let mut entry = e.mem.u32(this.addr() + 0xc);
    let end = entry.wrapping_add(e.mem.u32(this.addr() + 0x10).wrapping_mul(12));
    while entry != end {
        let agent = e.mem.u32(entry + 8);
        if agent != 0 {
            e.vcall(agent, 0x1c, &args![param]);
        }
        entry = entry.wrapping_add(12);
    }
    e.vcall(this.addr(), 0, &args![1u32]);
}

// Typed from 00d2f5a0
/// `hkpBvTreeAgent::invalidateTim` (Xbox PDB): calls slot 0x24 of every child agent in the
/// entry array that has one with the argument.
pub fn invalidate_tim(e: &mut Engine, this: Ptr, param: u32) {
    let mut entry = e.mem.u32(this.addr() + 0xc);
    let end = entry.wrapping_add(e.mem.u32(this.addr() + 0x10).wrapping_mul(12));
    while entry != end {
        let agent = e.mem.u32(entry + 8);
        if agent != 0 {
            e.vcall(agent, 0x24, &args![param]);
        }
        entry = entry.wrapping_add(12);
    }
}

// Typed from 00d2f5e0
/// `hkpBvTreeAgent::warpTime` (Xbox PDB): calls slot 0x28 of every child agent in the entry
/// array that has one with the two times (floats, copied through `FLD`/`FSTP`) and the third
/// word.
pub fn warp_time(e: &mut Engine, this: Ptr, old_time: f32, new_time: f32, third: u32) {
    let mut entry = e.mem.u32(this.addr() + 0xc);
    let end = entry.wrapping_add(e.mem.u32(this.addr() + 0x10).wrapping_mul(12));
    while entry != end {
        let agent = e.mem.u32(entry + 8);
        if agent != 0 {
            e.vcall(
                agent,
                0x28,
                &args![x87_quiet(old_time), x87_quiet(new_time), third],
            );
        }
        entry = entry.wrapping_add(12);
    }
}

// Typed from 00d2f690
/// `hkpBvTreeAgent::calcAabbLinearCast` (Xbox PDB): asks the shape (`*first`, vtable slot
/// 0x1C) for the AABB of the cast, using the relative transform of the two bodies' motions
/// (`00cb22f0`) and the float at `input + 8`, writing it to the `aabb` (min at +0, max at
/// +0x10); then widens it by the sweep displacement `d` (`004b4ab0` with `input + 0x50`): the
/// minimum gains `min(0, d)` and the maximum `max(0, d)` in each of the four lanes.
pub fn calc_aabb_linear_cast(e: &mut Engine, first: Ptr, second: Ptr, input: Ptr, aabb: Ptr) {
    let first_motion = e.mem.u32(first.addr() + 8);
    let second_motion = e.mem.u32(second.addr() + 8);
    let shape_owner = e.mem.u32(first.addr());
    e.with_stack(0x40, |e, transform| {
        e.call(
            TRANSFORM_SET_MUL_INVERSE_MUL,
            &args![transform, second_motion, first_motion],
        );
        let distance = x87_quiet(e.mem.f32(input.addr() + 8));
        e.vcall(shape_owner, 0x1c, &args![transform, distance, aabb]);
    });
    e.with_stack(0x10, |e, displacement| {
        e.call(
            SWEEP_DISPLACEMENT,
            &args![displacement, second_motion, input.addr() + 0x50],
        );
        let moved = load4(e, displacement.addr());
        let lower = load4(e, aabb.addr());
        let upper = load4(e, aabb.addr() + 0x10);
        for lane in 0..4u32 {
            let d = moved[lane as usize];
            e.mem.set_f32(
                aabb.addr() + 4 * lane,
                sdk::min_lane(0.0, d) + lower[lane as usize],
            );
            e.mem.set_f32(
                aabb.addr() + 0x10 + 4 * lane,
                sdk::max_lane(0.0, d) + upper[lane as usize],
            );
        }
    });
}

// Typed from 00d2f710
/// The AABB of the first body's shape against the second's (no engine-map name; cdecl, four
/// words): the relative transform of the two bodies' motions (`00cb22f0` with the second's
/// and the first's), then slot 0x1C of `*first` with the transform, the float at `input + 8`
/// and the `aabb` to fill. It is the first half of `00d2f690` without the sweep widening.
pub fn aabb_of_pair(e: &mut Engine, first: Ptr, second: Ptr, input: Ptr, aabb: Ptr) {
    let first_motion = e.mem.u32(first.addr() + 8);
    let second_motion = e.mem.u32(second.addr() + 8);
    e.with_stack(0x40, |e, transform| {
        e.call(
            TRANSFORM_SET_MUL_INVERSE_MUL,
            &args![transform, second_motion, first_motion],
        );
        let shape_owner = e.mem.u32(first.addr());
        let distance = x87_quiet(e.mem.f32(input.addr() + 8));
        e.vcall(shape_owner, 0x1c, &args![transform, distance, aabb]);
    });
}

// Typed from 00d2f760
/// `hkpBvTreeAgent::updateShapeCollectionFilter` (Xbox PDB): for every entry of the agent
/// array (key at +0, agent at +8) it takes the child shape for the key, builds the body
/// record and asks the input's filter whether the pair collides. When it does and the entry
/// holds the null agent (`00d107a0`), the dispatcher's create function makes one; when it
/// does and the entry holds a real agent, that agent's slot 0x20 is called with
/// `(first, record, input, destroy_word)`. When the filter refuses and the entry holds a real
/// agent, its slot 0x1C is called with `destroy_word` and the entry is set to the null agent.
pub fn update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    destroy_word: u32,
) {
    let this = this.addr();
    let second_owner = e.mem.u32(second.addr());
    let container = e.vcall(second_owner, 0x10, &args![]).u32();
    if (e.mem.u32(this + 0x10) as i32) <= 0 {
        return;
    }
    e.with_stack(0x220, |e, scratch| {
        let ctx = AgentContext {
            first,
            second,
            input,
            container,
            scratch: scratch.addr(),
        };
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let key = e.mem.u32(e.mem.u32(this + 0xc).wrapping_add(offset));
            let shape = child_record(e, &ctx, key);
            let key = e.mem.u32(e.mem.u32(this + 0xc).wrapping_add(offset));
            let enabled = filter_enabled(e, &ctx, key);
            let entry = e.mem.u32(this + 0xc).wrapping_add(offset);
            let null_agent = e.call(NULL_AGENT, &args![]).u32();
            if enabled {
                if e.mem.u32(entry + 8) == null_agent {
                    let owner_word = e.mem.u32(this + 8);
                    let agent = create_from_dispatcher(e, &ctx, shape, owner_word);
                    let entries = e.mem.u32(this + 0xc);
                    e.mem.set_u32(entries.wrapping_add(offset) + 8, agent);
                } else {
                    let entries = e.mem.u32(this + 0xc);
                    let agent = e.mem.u32(entries.wrapping_add(offset) + 8);
                    e.vcall(
                        agent,
                        0x20,
                        &args![first, scratch.addr() + 0x10, input, destroy_word],
                    );
                }
            } else if e.mem.u32(entry + 8) != null_agent {
                let entries = e.mem.u32(this + 0xc);
                let agent = e.mem.u32(entries.wrapping_add(offset) + 8);
                e.vcall(agent, 0x1c, &args![destroy_word]);
                let entry = e.mem.u32(this + 0xc).wrapping_add(offset);
                let null_agent = e.call(NULL_AGENT, &args![]).u32();
                e.mem.set_u32(entry + 8, null_agent);
            }
            index += 1;
            offset = offset.wrapping_add(12);
            if index >= e.mem.u32(this + 0x10) as i32 {
                break;
            }
        }
    });
}

// Typed from 00d2f8f0
/// `hkpBvTreeAgent::calcContentStatistics` (Xbox PDB): reports the agent array to the
/// collector (slot 0x14 with 3, `"AgentPtrs"`, the data, the used bytes, and the allocated
/// size from `00d06f80`) when the array's storage is on the heap (capacity word non-negative)
/// or the collector's byte at +0x10 is set, then reports every child agent that exists
/// (collector slot 0xC with `"Agent"`, the agent, 0). The second stack word is never read.
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, _unused_2: u32) {
    let this = this.addr();
    let capacity = e.mem.u32(this + 0x14);
    if (capacity as i32) >= 0 || e.mem.u8(collector.addr() + 0x10) != 0 {
        let data = e.mem.u32(this + 0xc);
        let allocated = e
            .call(
                STATISTICS_ALLOCATED_SIZE,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(12)],
            )
            .u32();
        let data = e.mem.u32(this + 0xc);
        let used = e.mem.u32(this + 0x10).wrapping_mul(12);
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, LABEL_AGENT_PTRS, data, used, allocated],
        );
    }
    let mut entry = e.mem.u32(this + 0xc);
    let end = entry.wrapping_add(e.mem.u32(this + 0x10).wrapping_mul(12));
    while entry != end {
        let agent = e.mem.u32(entry + 8);
        if agent != 0 {
            e.vcall(collector.addr(), 0xc, &args![LABEL_AGENT, agent, 0u32]);
        }
        entry = entry.wrapping_add(12);
    }
}

// Typed from 00d2f980
/// Initialises the fields of an `hkpBvTreeAgent` (vtable `010ce8f4`): the half-word at +6 set
/// to 1, the word at +8 to `owner`, the vtable, the entry array at +0xC emptied (data 0,
/// size 0, capacity word `0x80000000`) and the float at `0104da48` broadcast into the two
/// 16-byte cached boxes at +0x20 and +0x30. Returns `this`.
pub fn construct_agent(e: &mut Engine, this: Ptr, owner: u32) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u16(this_addr + 6, 1);
    e.mem.set_u32(this_addr + 8, owner);
    e.mem.set_u32(this_addr, AGENT_VTABLE);
    e.mem.set_u32(this_addr + 0xc, 0);
    e.mem.set_u32(this_addr + 0x10, 0);
    e.mem.set_u32(this_addr + 0x14, 0x8000_0000);
    let value = e.mem.u32(BOX_RESET_VALUE);
    for lane in 0..4 {
        e.mem.set_u32(this_addr + 0x30 + 4 * lane, value);
    }
    for lane in 0..4 {
        e.mem.set_u32(this_addr + 0x20 + 4 * lane, value);
    }
    this
}

// Typed from 00d2fac0
/// `hkpBvTreeAgent::prepareCollisionPartners` (Xbox PDB): brings the agent's entry array in
/// line with the shape keys overlapping the first body's box. It computes the box of the
/// first body's shape in the second's frame (relative transform `00cb22f0`, then slot 0x1C of
/// `*first` with a tolerance of `(input[2] * 0.5 + input[2])`); when the cached box flag
/// (`011b4284`) is set and the cached box (`this + 0x20`, `+0x30`) already holds the new box
/// in the first three lanes the function ends, otherwise the new box becomes the cached one.
/// The second body's shape (slot 0x30) then fills a stack array of keys (inline storage for
/// 0x80); the memory router's allocator (slot 0x24) is asked whether
/// `(keys - entries) << 7` bytes are available, and if not the out-of-memory state is set and
/// nothing more is done. Otherwise the entries are merged with the keys (`reconcile_agents`).
/// The array's heap storage is freed at the end.
pub fn prepare_collision_partners(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    destroy_word: u32,
) {
    let this = this.addr();
    let first_motion = e.mem.u32(first.addr() + 8);
    let second_motion = e.mem.u32(second.addr() + 8);
    e.with_stack(0x4d0, |e, frame| {
        let frame = frame.addr();
        let transform = frame + 0x490;
        let aabb = frame + 0x40;
        let keys = frame + 0x280;
        e.call(
            TRANSFORM_SET_MUL_INVERSE_MUL,
            &args![transform, second_motion, first_motion],
        );
        let half: f64 = e.global(HALF_F64);
        let distance = e.mem.f32(input.addr() + 8);
        let scaled = to_float(f64::from(x87_quiet(distance)) * half);
        let tolerance = to_float(f64::from(scaled) + f64::from(distance));
        let first_owner = e.mem.u32(first.addr());
        e.vcall(
            first_owner,
            0x1c,
            &args![transform, x87_quiet(tolerance), aabb],
        );
        if e.mem.u8(CACHED_BOX_FLAG) != 0 {
            let lower = load4(e, aabb);
            let upper = load4(e, aabb + 0x10);
            let cached_lower = load4(e, this + 0x20);
            let cached_upper = load4(e, this + 0x30);
            let inside = (0..3)
                .all(|lane| upper[lane] <= cached_upper[lane] && cached_lower[lane] <= lower[lane]);
            if inside {
                return;
            }
            store4(e, this + 0x20, lower);
            store4(e, this + 0x30, upper);
        }
        let second_owner = e.mem.u32(second.addr());
        e.mem.set_u32(keys, keys + 0xc);
        e.mem.set_u32(keys + 4, 0);
        e.mem.set_u32(keys + 8, 0x8000_0080);
        e.vcall(second_owner, 0x30, &args![aabb, keys]);
        let entry_count = e.mem.u32(this + 0x10);
        let key_count = e.mem.u32(keys + 4);
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let available = e
            .vcall(
                allocator,
                0x24,
                &args![key_count.wrapping_sub(entry_count) << 7],
            )
            .bool();
        if !available {
            e.call(SET_OUT_OF_MEMORY_STATE, &args![1u32]);
        } else {
            let container = e.vcall(second_owner, 0x10, &args![]).u32();
            e.with_stack(0x220, |e, scratch| {
                let ctx = AgentContext {
                    first,
                    second,
                    input,
                    container,
                    scratch: scratch.addr(),
                };
                reconcile_agents(e, this, &ctx, destroy_word, keys);
            });
        }
        free_key_array(e, keys);
    });
}

// Typed from 00d302d0
/// `hkpBvTreeAgent::processCollision` (Xbox PDB): a timed step that refreshes the agent's
// entries and then lets each child agent process its pair.
pub fn process_collision(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    output: Ptr,
) {
    sdk::monitor_start_record(e, LABEL_BV_TREE, LABEL_QUERY_TREE);
    let this = this.addr();
    let input_address = input.addr();
    let destroy_word = e.mem.u32(output.addr() + 4);
    e.with_stack(0x700, |e, frame| {
        let frame = frame.addr();
        let keys = frame + 0x2e0;
        let transform = frame + 0x80;
        let aabb = frame + 0x60;
        e.mem.set_u32(keys, frame + 0x2ec);
        e.mem.set_u32(keys + 4, 0);
        e.mem.set_u32(keys + 8, 0x8000_0080);
        let state_a = e.mem.u32(first.addr() + 8);
        let state_b = e.mem.u32(second.addr() + 8);
        e.call(
            TRANSFORM_SET_MUL_INVERSE_MUL,
            &args![transform, state_b, state_a],
        );
        let step = x87_quiet(e.mem.f32(input_address + 0x58));
        let a_scale = to_float(f64::from(x87_quiet(e.mem.f32(state_a + 0x5c))) * f64::from(step));
        let b_scale = to_float(f64::from(step) * f64::from(e.mem.f32(state_b + 0x5c)));
        let a_offset = sub4(load4(e, state_a + 0x40), load4(e, state_a + 0x50));
        let b_offset = sub4(load4(e, state_b + 0x50), load4(e, state_b + 0x40));
        let mut moved = add4(mul4(a_offset, [a_scale; 4]), mul4(b_offset, [b_scale; 4]));
        moved[3] = to_float(
            f64::from(x87_quiet(e.mem.f32(state_b + 0x9c)))
                * f64::from(b_scale)
                * f64::from(e.mem.f32(state_b + 0xa0))
                + f64::from(x87_quiet(e.mem.f32(state_a + 0x9c)))
                    * f64::from(a_scale)
                    * f64::from(e.mem.f32(state_a + 0xa0)),
        );
        let cached = if e.mem.u8(CACHED_BOX_FLAG) != 0 {
            Some(this + 0x20)
        } else {
            None
        };
        let rows = rows_of(e, state_b);
        let carried = rows_times(rows, moved);
        let first_owner = e.mem.u32(first.addr());
        let half: f64 = e.global(HALF_F64);
        let sweeping = e.mem.u32(e.mem.u32(input_address + 0x60) + 0x10) != 0;
        let (lower, upper, extents, motion) = if sweeping {
            let radius = x87_quiet(e.mem.f32(state_b + 0x9c));
            let own_term = to_float(
                f64::from(radius) * f64::from(radius) * f64::from(e.mem.f32(state_b + 0xa0)),
            );
            let combined = to_float(
                (f64::from(x87_quiet(e.mem.f32(state_a + 0x9c)))
                    + f64::from(e.mem.f32(state_b + 0x9c)))
                    * f64::from(e.mem.f32(state_a + 0xa0)),
            );
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let tolerance = to_float((f64::from(combined) + f64::from(own_term)) + margin);
            e.vcall(
                first_owner,
                0x1c,
                &args![transform, x87_quiet(tolerance), aabb],
            );
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let growth =
                to_float((margin + f64::from(e.mem.f32(state_a + 0xa0))) + f64::from(own_term));
            let difference = sub4(load4(e, state_a + 0x50), load4(e, state_b + 0x30));
            let local = rows_times(rows, difference);
            let box_lower = load4(e, aabb);
            let box_upper = load4(e, aabb + 0x10);
            let spread = [growth; 4];
            let widened_lower = max4(box_lower, sub4(local, spread));
            let widened_upper = min4(box_upper, add4(local, spread));
            store4(e, aabb, widened_lower);
            store4(e, aabb + 0x10, widened_upper);
            let box_extents = sub4(widened_upper, widened_lower);
            let total = if 0.0 < e.mem.f32(state_b + 0x9c) {
                let scale = to_float(
                    f64::from(x87_quiet(e.mem.f32(state_b + 0x5c)))
                        * f64::from(e.mem.f32(input_address + 0x58)),
                );
                let offset = sub4(local, load4(e, state_b + 0x80));
                let spin = load4(e, state_b + 0x90);
                #[allow(clippy::eq_op)]
                // the exe computes the fourth lane as x - x too (0, or a NaN)
                let turned = [
                    spin[2] * offset[1] - spin[1] * offset[2],
                    spin[0] * offset[2] - spin[2] * offset[0],
                    spin[1] * offset[0] - spin[0] * offset[1],
                    spin[3] * offset[3] - spin[3] * offset[3],
                ];
                add4(mul4(turned, [scale; 4]), carried)
            } else {
                carried
            };
            let zero = [0.0; 4];
            let lower = add4(min4(zero, total), widened_lower);
            let upper = add4(max4(zero, total), widened_upper);
            store4(e, aabb, lower);
            store4(e, aabb + 0x10, upper);
            (lower, upper, box_extents, total)
        } else {
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            e.vcall(
                first_owner,
                0x1c,
                &args![transform, x87_quiet(to_float(margin)), aabb],
            );
            let lower = load4(e, aabb);
            let upper = load4(e, aabb + 0x10);
            (lower, upper, sub4(upper, lower), carried)
        };

        let mut query = true;
        if let Some(cached) = cached {
            let cached_lower = load4(e, cached);
            let cached_upper = load4(e, cached + 0x10);
            let inside = (0..3)
                .all(|lane| cached_lower[lane] <= lower[lane] && upper[lane] <= cached_upper[lane]);
            if inside {
                query = false;
            } else {
                let margin = to_float(f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half);
                let growth_factor = x87_quiet(e.global::<f32>(GROWTH_FACTOR));
                let sweep_factor = x87_quiet(e.global::<f32>(SWEEP_FACTOR));
                let lowered = sub4(lower, [margin; 4]);
                let raised = add4([margin; 4], upper);
                let zero = [0.0; 4];
                let forward = mul4([sweep_factor; 4], max4(zero, motion));
                let grown = mul4([growth_factor; 4], extents);
                let sign: [u32; 4] = [0, 4, 8, 12].map(|offset| e.mem.u32(SIGN_MASK + offset));
                let negated: Lanes =
                    std::array::from_fn(|lane| f32::from_bits(grown[lane].to_bits() ^ sign[lane]));
                let backward = mul4([sweep_factor; 4], min4(zero, motion));
                let new_lower = add4(max4(forward, negated), lowered);
                let new_upper = add4(min4(backward, grown), raised);
                store4(e, aabb, new_lower);
                store4(e, aabb + 0x10, new_upper);
                store4(e, cached, new_lower);
                store4(e, cached + 0x10, new_upper);
            }
        }
        let second_owner = e.mem.u32(second.addr());
        if query {
            e.vcall(second_owner, 0x30, &args![aabb, keys]);
            let container = e.vcall(second_owner, 0x10, &args![]).u32();
            e.with_stack(0x220, |e, scratch| {
                let ctx = AgentContext {
                    first,
                    second,
                    input,
                    container,
                    scratch: scratch.addr(),
                };
                reconcile_agents(e, this, &ctx, destroy_word, keys);
            });
        }
        free_key_array(e, keys);

        // The narrow phase: every entry's agent processes its pair.
        let entries = e.mem.u32(this + 0xc);
        let entries_end = entries.wrapping_add(e.mem.u32(this + 0x10).wrapping_mul(12));
        let record = frame + 0x48;
        e.mem.set_u32(record + 8, state_b);
        e.mem.set_u32(record + 0xc, second.addr());
        sdk::monitor_record(e, LABEL_NARROW_PHASE);
        let container = e.vcall(second_owner, 0x10, &args![]).u32();
        let mut entry = entries;
        while entry != entries_end {
            let key = e.mem.u32(entry);
            let shape = e.vcall(container, 0x14, &args![key, frame + 0x4f0]).u32();
            e.mem.set_u32(record, shape);
            e.mem.set_u32(record + 4, e.mem.u32(entry));
            let agent = e.mem.u32(entry + 8);
            e.vcall(agent, 0x18, &args![first, record, input, output]);
            entry = entry.wrapping_add(12);
        }
        sdk::monitor_record(e, LABEL_END);
    });
}

/// The body of `staticGetClosestPoints` and `staticGetPenetrations`, which differ in the
/// dispatcher table offset and in the stop test on the collector's byte at +4.
fn static_tree_query(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    collector: u32,
    table_offset: u32,
    stop_on_flag: bool,
) {
    sdk::monitor_start_record(e, LABEL_BV_TREE, LABEL_QUERY_TREE);
    // The exe's frame: the AABB at +0x30, the key array at +0x50 (data, size, capacity) with
    // its inline storage at +0x5C, the body record at +0x20, the filter's answer byte at +0x1B
    // and a scratch buffer for child shapes at +0x260.
    e.with_stack(0x460, |e, frame| {
        let frame = frame.addr();
        typed_call!(
            FAMILY,
            0x00d2_f710,
            aabb_of_pair(e, first, second, input, Ptr::new(frame + 0x30))
        );
        let second_owner = e.mem.u32(second.addr());
        e.mem.set_u32(frame + 0x50, frame + 0x5c);
        e.mem.set_u32(frame + 0x54, 0);
        e.mem.set_u32(frame + 0x58, 0x8000_0080);
        e.vcall(second_owner, 0x30, &args![frame + 0x30, frame + 0x50]);
        sdk::monitor_record(e, LABEL_NARROW_PHASE);
        let first_shape_word = e.mem.u32(e.mem.u32(first.addr()) + 0xc);
        let mut cursor = e.mem.u32(frame + 0x50);
        let end = cursor.wrapping_add(e.mem.u32(frame + 0x54).wrapping_mul(4));
        e.mem.set_u32(frame + 0x28, e.mem.u32(second.addr() + 8));
        e.mem.set_u32(frame + 0x2c, second.addr());
        let container = e.vcall(second_owner, 0x10, &args![]).u32();
        while cursor != end {
            let key = e.mem.u32(cursor);
            let filter = e.mem.u32(input.addr() + 0xc) + 0xc;
            let answer = e
                .vcall(
                    filter,
                    4,
                    &args![frame + 0x1b, input, first, second, container, key],
                )
                .u32();
            if e.mem.u8(answer) != 0 {
                let shape = e.vcall(container, 0x14, &args![key, frame + 0x260]).u32();
                e.mem.set_u32(frame + 0x20, shape);
                e.mem.set_u32(frame + 0x24, e.mem.u32(cursor));
                let dispatcher = e.mem.u32(input.addr());
                let kind = e.mem.u8((first_shape_word.wrapping_add(0xd) << 5)
                    .wrapping_add(e.mem.u32(shape + 0xc))
                    .wrapping_add(dispatcher));
                let function = e
                    .mem
                    .u32(dispatcher + table_offset + u32::from(kind) * 0x14);
                e.call(function, &args![first, frame + 0x20, input, collector]);
                if stop_on_flag && e.mem.u8(collector + 4) != 0 {
                    break;
                }
            }
            cursor = cursor.wrapping_add(4);
        }
        sdk::monitor_record(e, LABEL_END);
        free_key_array(e, frame + 0x50);
    });
}

// Typed from 00d30f50
/// `hkpBvTreeAgent::staticLinearCast` (Xbox PDB): a timed cast of a body against a
/// bounding-volume tree: the AABB of the cast, the tree shape's (slot 0x30) keys overlapping
/// it, and for each key the child shape and the cast function from the dispatcher table at
/// `0x9AC + 0x14 * type`. The array's heap storage is freed at the end.
pub fn static_linear_cast(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    sdk::monitor_start_record(e, LABEL_BV_TREE, LABEL_QUERY_TREE);
    e.with_stack(0x460, |e, frame| {
        let frame = frame.addr();
        typed_call!(
            FAMILY,
            0x00d2_f690,
            calc_aabb_linear_cast(e, first, second, input, Ptr::new(frame + 0x30))
        );
        let shape_owner = e.mem.u32(second.addr());
        e.mem.set_u32(frame + 0x50, frame + 0x5c);
        e.mem.set_u32(frame + 0x54, 0);
        e.mem.set_u32(frame + 0x58, 0x8000_0080);
        e.vcall(shape_owner, 0x30, &args![frame + 0x30, frame + 0x50]);
        sdk::monitor_record(e, LABEL_NARROW_PHASE);
        let first_header = e.mem.u32(first.addr());
        let type_base = e.mem.u32(first_header + 0xc);
        let mut key_cursor = e.mem.u32(frame + 0x50);
        let key_end = key_cursor + e.mem.u32(frame + 0x54) * 4;
        e.mem.set_u32(frame + 0x28, e.mem.u32(second.addr() + 8));
        e.mem.set_u32(frame + 0x2c, second.addr());
        let container = e.vcall(shape_owner, 0x10, &args![]).u32();
        if key_cursor != key_end {
            let type_offset = type_base.wrapping_add(0xd) << 5;
            loop {
                let key = e.mem.u32(key_cursor);
                let shape = e.vcall(container, 0x14, &args![key, frame + 0x260]).u32();
                e.mem.set_u32(frame + 0x20, shape);
                e.mem.set_u32(frame + 0x24, e.mem.u32(key_cursor));
                let dispatcher = e.mem.u32(input.addr());
                let shape_data = e.mem.u32(shape + 0xc);
                let shape_type = e.mem.u8(shape_data
                    .wrapping_add(type_offset)
                    .wrapping_add(dispatcher));
                let function = e.mem.u32(dispatcher + 0x9ac + u32::from(shape_type) * 0x14);
                e.call(
                    function,
                    &args![first, frame + 0x20, input, cast_collector, start_collector],
                );
                key_cursor += 4;
                if key_cursor == key_end {
                    break;
                }
            }
        }
        sdk::monitor_record(e, LABEL_END);
        free_key_array(e, frame + 0x50);
    });
}

// Typed from 00d31110
/// `hkpBvTreeAgent::staticGetClosestPoints` (Xbox PDB; cdecl, four words): a timed query of
/// the closest points of a body against a bounding-volume tree, the function at
/// `0x9A8 + 0x14 * kind` of the dispatcher.
pub fn static_get_closest_points(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    collector: u32,
) {
    static_tree_query(e, first, second, input, collector, 0x9a8, false);
}

// Typed from 00d312f0
/// `hkpBvTreeAgent::staticGetPenetrations` (Xbox PDB; cdecl, four words): as
/// `staticGetClosestPoints` (`00d31110`) with the function at `0x9A4 + 0x14 * kind`, and the
/// loop ends as soon as the byte at `collector + 4` is non-zero after a call.
pub fn static_get_penetrations(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    static_tree_query(e, first, second, input, collector.addr(), 0x9a4, true);
}

// Typed from 00d314e0
/// Registers the tree agent's functions with a dispatcher (no engine-map name; cdecl, one
/// word): three entries through `00cfbbe0`, all built in the same 20-byte block on the stack.
/// The first is the symmetric one (create function `00d2fa00`, the flip functions `00d2e970`
/// and `00d2e9b0`, the symmetric cast `00d2e9f0`; both flag bytes 1) for the types (8, -1);
/// the second and third are direct (create functions `00d2f9d0` and `00d2fa40`, the static
/// queries `00d312f0`, `00d31110`, `00d30f50`; flag bytes 0 and 1) for the types (-1, 8) and
/// (8, 8).
pub fn register_agent(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, type_a, type_b) in [
            (
                [0x00d2_fa00, 0x00d2_e970, 0x00d2_e9b0, 0x00d2_e9f0],
                1u8,
                8u32,
                0xffff_ffff_u32,
            ),
            (
                [0x00d2_f9d0, 0x00d3_12f0, 0x00d3_1110, 0x00d3_0f50],
                0,
                0xffff_ffff,
                8,
            ),
            (
                [0x00d2_fa40, 0x00d3_12f0, 0x00d3_1110, 0x00d3_0f50],
                0,
                8,
                8,
            ),
        ] {
            for (index, word) in (0u32..).zip(words) {
                e.mem.set_u32(entry + 4 * index, word);
            }
            e.mem.set_u8(entry + 0x10, flag_a);
            e.mem.set_u8(entry + 0x11, 1);
            e.call(REGISTER_AGENT, &args![dispatcher, entry, type_a, type_b]);
        }
    });
}

// Typed from 00d315a0
/// `hkpBvTreeAgent::linearCast` (Xbox PDB): forwards its five words to `staticLinearCast`
/// (`00d30f50`). Virtual method: the first word is `this`, which the body never reads.
pub fn linear_cast(
    e: &mut Engine,
    _this: u32,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_0f50,
        static_linear_cast(e, first, second, input, cast_collector, start_collector)
    );
}

// Typed from 00d315d0
/// `hkpBvTreeAgent::getClosestPoints` (Xbox PDB): hands its four stack words on to the static
/// query `00d31110`; `this` is not used.
pub fn get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    collector: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_1110,
        static_get_closest_points(e, first, second, input, collector)
    );
}

// Typed from 00d315f0
/// `hkpBvTreeAgent::getPenetrations` (Xbox PDB): hands its four stack words on to the static
/// query `00d312f0`; `this` is not used.
pub fn get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00d3_12f0,
        static_get_penetrations(e, first, second, input, collector)
    );
}

/// Allocates `size` bytes the way the agent create functions do: the thread's memory router
/// has the allocator at `+0x10`; its virtual slot `4` hands out the block, whose size goes
/// into the 16-bit word at `+4`.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the size in a 16-bit word
fn allocate_agent_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(block.wrapping_add(4), size as u16);
    block
}

// Typed from 00d2f9d0
/// Unnamed in the engine map (cdecl, four words of which only the last, `owner`, is read): a
/// create function of the bounding-volume tree pair. Allocates the 0x40-byte agent and runs
/// the constructor `00d2f980` on it with `owner`. Answers the agent.
pub fn create_agent(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    owner: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x40);
    typed_call!(
        FAMILY,
        0x00d2_f980,
        construct_agent(e, Ptr::new(agent), owner)
    )
    .addr()
}

// Typed from 00d2fa00
/// Unnamed in the engine map (cdecl, four words of which only the last, `owner`, is read): the
/// create function of the flipped bounding-volume tree agent. Allocates the 0x40-byte agent,
/// runs the constructor `00d2f980` with `owner` and stores the vtable `010ce9bc`. Answers the
/// agent.
pub fn create_flipped_agent(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    owner: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x40);
    typed_call!(
        FAMILY,
        0x00d2_f980,
        construct_agent(e, Ptr::new(agent), owner)
    );
    e.mem.set_u32(agent, 0x010c_e9bc);
    agent
}

// Typed from 00d2fa40
/// Unnamed in the engine map (cdecl, four words `body_a`, `body_b`, `_unused_2`, `owner`):
/// chooses between the two create functions by the float at `+0xa0` of the object each body's
/// word at `+8` points to. When `body_b`'s is above `body_a`'s (`FCOMPP`, a NaN counts as not
/// above) it makes the agent as `00d2f9d0` does; otherwise as `00d2fa00` does (the flipped
/// agent, vtable `010ce9bc`). Answers the agent.
pub fn create_agent_for_pair(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_2: u32,
    owner: u32,
) -> u32 {
    let motion_a = e.mem.u32(body_a.addr().wrapping_add(8));
    let first = x87_load32(e.mem.u32(motion_a.wrapping_add(0xa0)));
    let motion_b = e.mem.u32(body_b.addr().wrapping_add(8));
    let second = x87_load32(e.mem.u32(motion_b.wrapping_add(0xa0)));
    if second > first {
        let agent = allocate_agent_block(e, 0x40);
        typed_call!(
            FAMILY,
            0x00d2_f980,
            construct_agent(e, Ptr::new(agent), owner)
        )
        .addr()
    } else {
        let agent = allocate_agent_block(e, 0x40);
        typed_call!(
            FAMILY,
            0x00d2_f980,
            construct_agent(e, Ptr::new(agent), owner)
        );
        e.mem.set_u32(agent, 0x010c_e9bc);
        agent
    }
}
