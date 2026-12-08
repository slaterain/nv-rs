//! The actor's factions (the `Actor` unit, `008b7c00` to `008b8e20`): the merge of the base
//! form's faction list with the reference's faction changes into a buffer of 128 entries
//! (`Actor::IntegrateFactionLists`), and what is built on it: the minor and major crimes added to
//! the factions that care about crime (`Actor::AddFactionMinorCrime`, `AddFactionMajorCrime`, the
//! faction's crime flag), the sums of two faction words, the faction relation between two actors,
//! `Actor::GetFactionRank`, `SetFactionsThatCareAboutCrime` and `HasFactionThatCaresAboutCrime`,
//! the rank's set and change, the changes' store, and `Actor::GetFactionFightReaction` with the
//! reaction's combination.
//!
//! **Native.** Between these and the AI family's other functions (`Actor::IsInFaction`, the
//! generic location getter) the calls are typed calls; the other families' typed functions are
//! typed calls too (the leaves' list node and next, the form id; the extra data's faction changes
//! and their creation; the faction's word at +0x48; the reaction form's reaction). Three
//! one-instruction callees are done in place, as `Actor::IsInFaction` does them: the reference's
//! base form (`004181e0`, +0x20), its extra data list (`005d43c0`, +0x44) and the base form's
//! faction list (`005d8a70`, +0x2c of the form's +0x30). The actor's slot 0x48 is called through the slot, the log line on
//! an overflow (`005b5e40`) by address, as a fix can replace it, and every other callee by
//! address, as the exe calls it. The stack frames and the buffers in them are the exe's: the
//! merge writes them through the buffer word it gets.
//!
//! **Threads and floats.** These run on main and on the AI threads; there are no floats.

use super::{actor_frame, movement, FAMILY};
use crate::{dispatch, extra_data, multibound};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The player character (the global word).
const PLAYER: u32 = 0x011d_ea3c;
/// The overflow's log line format.
const OVERFLOW_MESSAGE: u32 = 0x0108_4f40;
/// The entries a buffer of the callers holds.
const CAPACITY: u32 = 0x80;
/// The merge's start of an empty search and the relation search's starts.
const NOT_FOUND: u32 = u32::MAX;
const NO_BEST: i32 = -100_000;
const NO_LOWEST: i32 = 100_000;

/// The base form's faction list head: the base form (`004181e0`, +0x20), `005d8a70` (+0x2c) of its
/// +0x30, both in place.
fn faction_list_head(e: &Engine, actor: u32) -> u32 {
    let form = e.mem.u32(actor.wrapping_add(0x20));
    form.wrapping_add(0x30).wrapping_add(0x2c)
}

/// The reference's extra data list (`005d43c0`, +0x44, in place).
fn extra_list(actor: u32) -> u32 {
    actor.wrapping_add(0x44)
}

/// The faction changes of the reference's extra data list (`0042e800`), or 0.
fn faction_changes(e: &mut Engine, actor: u32) -> u32 {
    let list = extra_list(actor);
    typed_call!(
        extra_data::FAMILY,
        0x0042_e800,
        extra_data::more_setters::faction_changes(e, list)
    )
}

/// The changes' own list (+0xc), or 0 without changes.
fn changes_list(e: &Engine, changes: u32) -> u32 {
    if changes == 0 {
        0
    } else {
        e.mem.u32(changes.wrapping_add(0xc))
    }
}

/// The merge of the base form's list and the changes' list into `buffer`.
fn integrate(e: &mut Engine, this: Ptr, buffer: u32, head: u32, second: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x008b_8ca0,
        integrate_faction_lists(e, this, buffer, CAPACITY, head, second)
    )
}

/// The actor's factions into `buffer` (the list head, then the changes, then the merge); with the
/// changes.
fn collect_factions(e: &mut Engine, this: Ptr, buffer: u32) -> (u32, u32) {
    let head = faction_list_head(e, this.addr());
    let changes = faction_changes(e, this.addr());
    let second = changes_list(e, changes);
    (integrate(e, this, buffer, head, second), changes)
}

/// The `index`th entry of a buffer.
fn entry_at(e: &Engine, buffer: u32, index: u32) -> u32 {
    e.mem.u32(buffer.wrapping_add(4 * index))
}

/// Whether a faction cares about crime ([`cares_about_crime`] as a typed call).
fn cares(e: &mut Engine, faction: u32) -> bool {
    typed_call!(FAMILY, 0x008b_7d00, cares_about_crime(e, Ptr::new(faction)))
}

/// The faction of a list node's entry (`006815c0`'s word): the entry when its rank byte (+4) is
/// not negative.
fn ranked_entry(e: &mut Engine, node: u32) -> Option<u32> {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    let entry = e.mem.u32(slot);
    (entry != 0 && e.mem.i8(entry.wrapping_add(4)) > -1).then_some(entry)
}

/// The next node of a list (`00726070`).
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The minor or major crime added (`callee`) to every faction of the actor that cares about crime.
fn add_crime(e: &mut Engine, this: Ptr, callee: u32, first: u32, second: u8) {
    e.with_stack(0x21c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        let (count, _) = collect_factions(e, this, buffer);
        for index in 0..count {
            let faction = entry_at(e, buffer, index);
            if faction != 0 && cares(e, faction) {
                e.call(callee, &args![faction, first, u32::from(second)]);
            }
        }
    });
}

// Typed from 008b7c00
/// `Actor::AddFactionMinorCrime` (Xbox PDB; `thiscall`, `RET 8`): `005fda00(faction, first,
/// second)` for every faction of the actor that cares about crime (the buffer at +0xc of a
/// 0x21c-byte frame).
pub fn add_faction_minor_crime(e: &mut Engine, this: Ptr, first: u32, second: u8) {
    add_crime(e, this, 0x005f_da00, first, second);
}

// Typed from 008b7d00
/// Whether a faction cares about crime: bit 0x100 of its flag word (+0x34; `thiscall`).
pub fn cares_about_crime(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x34)) & 0x100 != 0
}

// Typed from 008b7d20
/// `Actor::AddFactionMajorCrime` (Xbox PDB; `thiscall`, `RET 8`): `005fda50(faction, first,
/// second)` for every faction of the actor that cares about crime (the buffer at +0xc of a
/// 0x21c-byte frame).
pub fn add_faction_major_crime(e: &mut Engine, this: Ptr, first: u32, second: u8) {
    add_crime(e, this, 0x005f_da50, first, second);
}

// Typed from 008b7e20
/// The sum of the word at +0x48 (`006733e0`) over the actor's factions (`thiscall`; the buffer at
/// +0xc of a 0x21c-byte frame).
pub fn faction_sum_48(e: &mut Engine, this: Ptr) -> i32 {
    e.with_stack(0x21c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        let (count, _) = collect_factions(e, this, buffer);
        let mut sum: u32 = 0;
        for index in 0..count {
            let faction = entry_at(e, buffer, index);
            if faction != 0 {
                let word = typed_call!(
                    multibound::FAMILY,
                    0x0067_33e0,
                    multibound::getters::word_at_48(e, Ptr::new(faction))
                );
                sum = sum.wrapping_add(word);
            }
        }
        sum as i32
    })
}

// Typed from 008b7f00
/// The sum of the word at +0x44 (`008041a0`) over the actor's factions (`thiscall`; the buffer at
/// +0xc of a 0x21c-byte frame).
pub fn faction_sum_44(e: &mut Engine, this: Ptr) -> i32 {
    e.with_stack(0x21c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        let (count, _) = collect_factions(e, this, buffer);
        let mut sum: u32 = 0;
        for index in 0..count {
            let faction = entry_at(e, buffer, index);
            if faction != 0 {
                let word = typed_call!(
                    FAMILY,
                    0x0080_41a0,
                    actor_frame::generic_location(e, Ptr::new(faction))
                );
                sum = sum.wrapping_add(word);
            }
        }
        sum as i32
    })
}

// Typed from 008b7fe0
/// The faction relation between two actors (`thiscall(this, other, found, first, second)`, `RET
/// 0x10`): both actors' factions merged (the base lists and changes of both read first; the
/// buffers at +0x1c and +0x22c of a 0x444-byte frame, both merged for `this`), then every pair:
/// a shared faction's `0048bf50(faction + 0x24, faction)` is taken above the best so far (from
/// -100000); while none is taken, a pair's `0048bf50(first + 0x24, second)` is taken below the
/// lowest so far (from 100000). A taken pair sets `*found` to 1 and `*first`, `*second` to its
/// factions. The value taken last, or 0.
pub fn faction_relation(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    found: Ptr,
    first: Ptr,
    second: Ptr,
) -> i32 {
    let mut best = NO_BEST;
    let mut lowest = NO_LOWEST;
    let mut result: i32 = 0;
    let head_a = faction_list_head(e, this.addr());
    let head_b = faction_list_head(e, other.addr());
    let changes_a = faction_changes(e, this.addr());
    let changes_b = faction_changes(e, other.addr());
    e.with_stack(0x444, |e, frame| {
        let buffer_a = frame.addr() + 0x1c;
        let buffer_b = frame.addr() + 0x22c;
        let second_a = changes_list(e, changes_a);
        let count_a = integrate(e, this, buffer_a, head_a, second_a);
        let second_b = changes_list(e, changes_b);
        let count_b = integrate(e, this, buffer_b, head_b, second_b);
        for i in 0..count_a {
            let faction_a = entry_at(e, buffer_a, i);
            if faction_a == 0 {
                continue;
            }
            for j in 0..count_b {
                let faction_b = entry_at(e, buffer_b, j);
                if faction_b == 0 {
                    continue;
                }
                let pair = if faction_a == faction_b {
                    let value = e
                        .call(0x0048_bf50, &args![faction_a.wrapping_add(0x24), faction_a])
                        .i32();
                    (value > best).then(|| {
                        best = value;
                        value
                    })
                } else if best == NO_BEST {
                    let value = e
                        .call(0x0048_bf50, &args![faction_a.wrapping_add(0x24), faction_b])
                        .i32();
                    (value < lowest).then(|| {
                        lowest = value;
                        value
                    })
                } else {
                    None
                };
                if let Some(value) = pair {
                    e.mem.set_u32(found.addr(), 1);
                    e.mem.set_u32(first.addr(), faction_a);
                    e.mem.set_u32(second.addr(), faction_b);
                    result = value;
                }
            }
        }
    });
    result
}

// Typed from 008b8290
/// `Actor::GetFactionRank` (Xbox PDB; `thiscall`, `RET 8`): 1 when `faction` is one of the
/// actor's factions, else -1 (the buffer at +0xc of a 0x21c-byte frame). The second word is never
/// read.
pub fn faction_rank(e: &mut Engine, this: Ptr, faction: u32, _unread: u32) -> i32 {
    e.with_stack(0x21c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        let (count, _) = collect_factions(e, this, buffer);
        if (0..count).any(|index| entry_at(e, buffer, index) == faction) {
            1
        } else {
            -1
        }
    })
}

// Typed from 008b8360
/// `Actor::SetFactionsThatCareAboutCrime` (Xbox PDB; `thiscall`, `RET 8`): for every faction of
/// the actor that cares about crime and that `other` is in (`Actor::IsInFaction`),
/// `0047eb90(faction, 1)` and `009ebae0(third, faction)`; whether any did (the buffer at +0x14 of
/// a 0x224-byte frame).
pub fn set_factions_that_care_about_crime(e: &mut Engine, this: Ptr, other: Ptr, third: Ptr) -> u8 {
    e.with_stack(0x224, |e, frame| {
        let buffer = frame.addr() + 0x14;
        let (count, _) = collect_factions(e, this, buffer);
        let mut any: u8 = 0;
        for index in 0..count {
            let faction = entry_at(e, buffer, index);
            if faction != 0
                && cares(e, faction)
                && typed_call!(
                    FAMILY,
                    0x008b_8e90,
                    movement::is_in_faction(e, other, faction)
                )
            {
                e.call(0x0047_eb90, &args![faction, 1u32]);
                e.call(0x009e_bae0, &args![third, faction]);
                any = 1;
            }
        }
        any
    })
}

// Typed from 008b8490
/// `Actor::HasFactionThatCaresAboutCrime` (Xbox PDB; `thiscall`): whether any faction of the actor
/// cares about crime (the buffer at +0x14 of a 0x224-byte frame).
pub fn has_faction_that_cares_about_crime(e: &mut Engine, this: Ptr) -> u8 {
    e.with_stack(0x224, |e, frame| {
        let buffer = frame.addr() + 0x14;
        let (count, _) = collect_factions(e, this, buffer);
        for index in 0..count {
            let faction = entry_at(e, buffer, index);
            if faction != 0 && cares(e, faction) {
                return 1;
            }
        }
        0
    })
}

/// The faction changes, created (`0042e760`) and read again when missing.
fn changes_made(e: &mut Engine, this: Ptr, changes: u32) -> u32 {
    if changes != 0 {
        return changes;
    }
    let list = extra_list(this.addr());
    typed_call!(
        extra_data::FAMILY,
        0x0042_e760,
        extra_data::more_setters::add_faction_changes(e, list)
    );
    faction_changes(e, this.addr())
}

// Typed from 008b8580
/// Sets the actor's rank in `faction` (`thiscall`, `RET 8`; nothing for faction 0): slot 0x48
/// (0x80000000) first, then the factions merged (the buffer at +0x14 of a 0x224-byte frame) and
/// the changes made when missing. A faction the actor has is removed from the changes for rank
/// -1 (`00436e10`) and set in them otherwise (`00436f20`); a new one is added (`00436f80`). The
/// rank goes out sign-extended.
pub fn set_faction_rank(e: &mut Engine, this: Ptr, faction: u32, rank: u8) {
    if faction == 0 {
        return;
    }
    e.vcall(this.addr(), 0x48, &args![0x8000_0000u32]);
    e.with_stack(0x224, |e, frame| {
        let buffer = frame.addr() + 0x14;
        let (count, changes) = collect_factions(e, this, buffer);
        let changes = changes_made(e, this, changes);
        let signed = i32::from(rank as i8) as u32;
        let known = (0..count).any(|index| entry_at(e, buffer, index) == faction);
        if !known {
            e.call(0x0043_6f80, &args![changes, faction, signed]);
        } else if rank as i8 == -1 {
            e.call(0x0043_6e10, &args![changes, faction]);
        } else {
            e.call(0x0043_6f20, &args![changes, faction, signed]);
        }
    });
}

// Typed from 008b86e0
/// Changes the actor's rank in `faction` by `delta` (a signed byte; `thiscall`, `RET 0xc`; nothing
/// for faction 0): with a faction the actor has (`Actor::GetFactionRank` above -1, `third` passed
/// on as its unread word), the rank plus `delta`, at least 0, is set ([`set_faction_rank`]).
pub fn change_faction_rank(e: &mut Engine, this: Ptr, faction: u32, delta: u8, third: u8) {
    if faction == 0 {
        return;
    }
    let rank = typed_call!(
        FAMILY,
        0x008b_8290,
        faction_rank(e, this, faction, u32::from(third))
    );
    if rank > -1 {
        let rank = (rank + i32::from(delta as i8)).max(0);
        let byte = rank.to_le_bytes()[0];
        typed_call!(
            FAMILY,
            0x008b_8580,
            set_faction_rank(e, this, faction, byte)
        );
    }
}

// Typed from 008b8740
/// Combines a running reaction with the reaction of `faction` (+0x24, `0048c1b0`) to `other`
/// (`cdecl`): reaction 0 takes the new one, 1 takes it when it is not 0, 3 takes it when it is 2;
/// any other is kept.
pub fn combine_reaction(e: &mut Engine, reaction: i32, faction: Ptr, other: u32) -> i32 {
    let reactions = Ptr::new(faction.addr().wrapping_add(0x24));
    let new = typed_call!(
        dispatch::FAMILY,
        0x0048_c1b0,
        dispatch::refs::reaction(e, reactions, other)
    ) as i32;
    match reaction {
        0 => new,
        1 if new != 0 => new,
        3 if new == 2 => new,
        _ => reaction,
    }
}

/// The reaction combined ([`combine_reaction`] as a typed call).
fn combine(e: &mut Engine, reaction: i32, faction: u32, other: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x008b_8740,
        combine_reaction(e, reaction, Ptr::new(faction), other)
    )
}

/// Whether `other` is the player and `005a2270` accepts the faction.
fn friendly_to_player(e: &mut Engine, other: Ptr, faction: u32) -> bool {
    other.addr() == e.mem.u32(PLAYER) && e.call(0x005a_2270, &args![faction]).bool()
}

// Typed from 008b87a0
/// `Actor::GetFactionFightReaction` (Xbox PDB; `thiscall(this, other, player_flag)`, `RET 8`): the
/// reaction of `this`'s factions towards `other`'s, every pair combined ([`combine_reaction`]); 2
/// ends it at once. Without changes on either actor the base lists are walked (entries with a
/// negative rank left out); an actor with changes has its factions merged instead (into the
/// buffers at +0x644, +0x42c, or +0x14 and +0x21c with both, of a 0x86c-byte frame, each merged
/// for `this`). A faction of `this` that `005a2270` accepts when `other` is the player makes the
/// result 1 and sets the byte `*player_flag` to 1 (not with changes on both) in place of its
/// pairs.
pub fn faction_fight_reaction(e: &mut Engine, this: Ptr, other: Ptr, player_flag: Ptr) -> i32 {
    let mut result: i32 = 0;
    let head_a = faction_list_head(e, this.addr());
    let head_b = faction_list_head(e, other.addr());
    let changes_a = faction_changes(e, this.addr());
    let changes_b = faction_changes(e, other.addr());
    let flag = player_flag.addr();
    match (changes_a != 0, changes_b != 0) {
        (false, false) => {
            let mut node_a = head_a;
            while node_a != 0 {
                if let Some(entry_a) = ranked_entry(e, node_a) {
                    let faction_a = e.mem.u32(entry_a);
                    if friendly_to_player(e, other, faction_a) {
                        result = 1;
                        e.mem.set_u8(flag, 1);
                    } else {
                        let mut node_b = head_b;
                        while node_b != 0 {
                            if let Some(entry_b) = ranked_entry(e, node_b) {
                                let faction_a = e.mem.u32(entry_a);
                                let faction_b = e.mem.u32(entry_b);
                                result = combine(e, result, faction_a, faction_b);
                                if result == 2 {
                                    return 2;
                                }
                            }
                            node_b = next_node(e, node_b);
                        }
                    }
                }
                node_a = next_node(e, node_a);
            }
            result
        }
        (true, false) => e.with_stack(0x86c, |e, frame| {
            let buffer = frame.addr() + 0x644;
            let second = e.mem.u32(changes_a.wrapping_add(0xc));
            let count = integrate(e, this, buffer, head_a, second);
            for i in 0..count {
                let faction_a = entry_at(e, buffer, i);
                if faction_a == 0 {
                    continue;
                }
                if friendly_to_player(e, other, faction_a) {
                    result = 1;
                    e.mem.set_u8(flag, 1);
                    continue;
                }
                let mut node_b = head_b;
                while node_b != 0 {
                    if let Some(entry_b) = ranked_entry(e, node_b) {
                        let faction_b = e.mem.u32(entry_b);
                        result = combine(e, result, faction_a, faction_b);
                        if result == 2 {
                            return 2;
                        }
                    }
                    node_b = next_node(e, node_b);
                }
            }
            result
        }),
        (false, true) => e.with_stack(0x86c, |e, frame| {
            let buffer = frame.addr() + 0x42c;
            let second = e.mem.u32(changes_b.wrapping_add(0xc));
            let count = integrate(e, this, buffer, head_b, second);
            let mut node_a = head_a;
            while node_a != 0 {
                if let Some(entry_a) = ranked_entry(e, node_a) {
                    let faction_a = e.mem.u32(entry_a);
                    if friendly_to_player(e, other, faction_a) {
                        result = 1;
                        e.mem.set_u8(flag, 1);
                    } else {
                        for j in 0..count {
                            let faction_b = entry_at(e, buffer, j);
                            if faction_b != 0 {
                                result = combine(e, result, faction_a, faction_b);
                                if result == 2 {
                                    return 2;
                                }
                            }
                        }
                    }
                }
                node_a = next_node(e, node_a);
            }
            result
        }),
        (true, true) => e.with_stack(0x86c, |e, frame| {
            let buffer_a = frame.addr() + 0x14;
            let buffer_b = frame.addr() + 0x21c;
            let second_a = e.mem.u32(changes_a.wrapping_add(0xc));
            let count_a = integrate(e, this, buffer_a, head_a, second_a);
            let second_b = e.mem.u32(changes_b.wrapping_add(0xc));
            let count_b = integrate(e, this, buffer_b, head_b, second_b);
            for i in 0..count_a {
                let faction_a = entry_at(e, buffer_a, i);
                if faction_a == 0 {
                    continue;
                }
                if friendly_to_player(e, other, faction_a) {
                    result = 1;
                    continue;
                }
                for j in 0..count_b {
                    let faction_b = entry_at(e, buffer_b, j);
                    if faction_b != 0 {
                        result = combine(e, result, faction_a, faction_b);
                        if result == 2 {
                            return 2;
                        }
                    }
                }
            }
            result
        }),
    }
}

/// The log line of a full buffer (`005b5e40(3, format, capacity, name, form id)`, the form id
/// `0084e3a0` read first, the name `0055d520`); the capacity is returned.
fn overflow(e: &mut Engine, this: Ptr, capacity: u32) -> u32 {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e.call(0x0055_d520, &args![this]).u32();
    e.call(
        0x005b_5e40,
        &args![3u32, OVERFLOW_MESSAGE, capacity, name, form_id],
    );
    capacity
}

// Typed from 008b8ca0
/// `Actor::IntegrateFactionLists` (Xbox PDB; `thiscall(this, buffer, capacity, first, second)`,
/// `RET 0x10`): the factions of the list `first` whose rank byte (+4 of the entry) is not
/// negative into `buffer`, then the list `second` merged: a faction already there (the last
/// match) is zeroed for rank -1, a new one with a rank not negative is appended. A buffer that
/// reaches `capacity` logs it and answers `capacity`. The number of entries.
pub fn integrate_faction_lists(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    capacity: u32,
    first: u32,
    second: u32,
) -> u32 {
    let mut count: u32 = 0;
    let mut node = first;
    while node != 0 {
        if let Some(entry) = ranked_entry(e, node) {
            let faction = e.mem.u32(entry);
            e.mem.set_u32(buffer.wrapping_add(4 * count), faction);
            count += 1;
            if count >= capacity {
                return overflow(e, this, capacity);
            }
        }
        node = next_node(e, node);
    }
    let mut node = second;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if entry != 0 {
            let faction = e.mem.u32(entry);
            let rank = e.mem.i8(entry.wrapping_add(4));
            let found = (0..count)
                .rev()
                .find(|&index| entry_at(e, buffer, index) == faction)
                .unwrap_or(NOT_FOUND);
            if found != NOT_FOUND {
                if rank == -1 {
                    e.mem.set_u32(buffer.wrapping_add(4 * found), 0);
                }
            } else if rank > -1 {
                e.mem.set_u32(buffer.wrapping_add(4 * count), faction);
                count += 1;
                if count >= capacity {
                    return overflow(e, this, capacity);
                }
            }
        }
        node = next_node(e, node);
    }
    count
}

// Typed from 008b8e20
/// Adds `faction` with `rank` to the actor's faction changes (`00436f80`; `thiscall`, `RET 8`):
/// slot 0x48 (0x80000000) first, the changes made when missing; nothing when there are still none.
pub fn add_faction_change(e: &mut Engine, this: Ptr, faction: u32, rank: u32) {
    e.vcall(this.addr(), 0x48, &args![0x8000_0000u32]);
    let changes = faction_changes(e, this.addr());
    let changes = changes_made(e, this, changes);
    if changes != 0 {
        e.call(0x0043_6f80, &args![changes, faction, rank]);
    }
}
