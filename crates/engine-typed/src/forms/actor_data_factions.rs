//! The functions after `TESActorBaseData`'s unit (no names in the Xbox PDB map): the actor data
//! block's save into and load from a save buffer (`TESActorBase`'s buffered save and load call
//! them on its component at +0x30), the walk that flags the player's factions among the
//! component's, the three faction flag wrappers, and the faction list's membership test.
//!
//! The component's fields used: the base flags at +4, the actor data block (`ACTOR_BASE_DATA`, Xbox
//! PDB) from +4 for 0x18 bytes, and the faction list (`BSSimpleList<FACTION_RANK *>`) whose head
//! node is at +0x2c; a `FACTION_RANK` starts with its faction. A faction's flag word is at +0x34.
//!
//! **Native.** The one-line bodies the exe calls are done in place, each the body it holds (checked
//! in the exe): a save buffer's save kind (`00428110`, its word at +0x17) and its bits (`004280f0`),
//! the base flags' test (`00461580`), the faction list's head (`005d8a70`) and a reference's base
//! object (`004181e0` through `007af430`, the word at +0x20). `GetFactionRank` and `SetFlagBit` are
//! this family's typed calls, and so are the wrappers from the walk. What stays a call by address:
//! the save buffer's write and the load buffer's read, and the faction's flag setter (`005fc970`).
//!
//! No floats.

use super::{actor_base_data, FAMILY};
use engine_core::{args, typed_call, Engine};

/// A save buffer's save kind (`00428110`) and the kind bit that carries the actor data.
const BUFFER_SAVE_KIND: u32 = 0x17;
const SAVE_KIND_ACTOR_DATA: u32 = 2;
const SAVE_BUFFER_WRITE: u32 = 0x0086_5e50;
const LOAD_BUFFER_READ: u32 = 0x0086_4980;
/// The base flags, and the actor data block that starts with them.
const BASE_FLAGS: u32 = 4;
const ACTOR_DATA: u32 = 4;
const ACTOR_DATA_SIZE: u32 = 0x18;
/// The base flag the load writes back through `SetFlagBit`, which marks the form changed.
const RESTORED_FLAG: u32 = 1;
/// The global holding the player reference, its base object (+0x20) and that form's
/// `TESActorBaseData` (+0x30).
const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
const REFERENCE_BASE_OBJECT: u32 = 0x20;
const ACTOR_BASE_DATA: u32 = 0x30;
/// `GetFactionRank`'s answer for a form outside the faction.
const NOT_A_MEMBER: i32 = -1;
/// The faction's flag setter: `this`, mask, value.
const FACTION_SET_FLAGS: u32 = 0x005f_c970;
/// The faction flag bits the wrappers set or clear.
const FACTION_FLAG_10: u32 = 0x10;
const FACTION_FLAG_20: u32 = 0x20;
const FACTION_FLAG_40: u32 = 0x40;

fn buffer_has_actor_data(e: &mut Engine, buffer: u32) -> bool {
    e.mem.u32(buffer.wrapping_add(BUFFER_SAVE_KIND)) & SAVE_KIND_ACTOR_DATA != 0
}

// Typed from 0047ea30
/// The actor data block written to a save buffer when its save kind carries it (`thiscall`,
/// `RET 4`).
pub fn save_to_buffer(e: &mut Engine, this: u32, buffer: u32) {
    if buffer_has_actor_data(e, buffer) {
        e.call(
            SAVE_BUFFER_WRITE,
            &args![buffer, this.wrapping_add(ACTOR_DATA), ACTOR_DATA_SIZE, 0u32],
        );
    }
}

// Typed from 0047ea70
/// The actor data block read from a load buffer when its save kind carries it (`thiscall`,
/// `RET 4`); flag 1's state from before the read is then set again through `SetFlagBit` with the
/// form marked changed.
pub fn load_from_buffer(e: &mut Engine, this: u32, buffer: u32) {
    if !buffer_has_actor_data(e, buffer) {
        return;
    }
    let before = u8::from(e.mem.u32(this.wrapping_add(BASE_FLAGS)) & RESTORED_FLAG != 0);
    e.call(
        LOAD_BUFFER_READ,
        &args![buffer, this.wrapping_add(ACTOR_DATA), ACTOR_DATA_SIZE],
    );
    typed_call!(
        FAMILY,
        0x0047_dd50,
        actor_base_data::set_flag_bit(e, this, RESTORED_FLAG, before, 1)
    );
}

// Typed from 0047ead0
/// For each faction of the list (up to the first null item) that the player's base form ranks in
/// (`GetFactionRank` with the faction flag checked), the faction's flag 0x40 set for `mode` 0, 0x20
/// for 1, 0x10 for 2 (`thiscall`, `RET 4`). The player is read again for each faction.
pub fn flag_player_factions(e: &mut Engine, this: u32, mode: u32) {
    let mut node = actor_base_data::faction_list_head(this);
    while node != 0 && actor_base_data::node_item(e, node) != 0 {
        let rank = actor_base_data::node_item(e, node);
        let faction = e.mem.u32(rank);
        if rank != 0 {
            let player = e.mem.u32(PLAYER_REFERENCE);
            let base = e.mem.u32(player.wrapping_add(REFERENCE_BASE_OBJECT));
            let data = base.wrapping_add(ACTOR_BASE_DATA);
            let player_rank = typed_call!(
                FAMILY,
                0x0047_d680,
                actor_base_data::faction_rank(e, data, faction, 1)
            );
            if player_rank != NOT_A_MEMBER {
                match mode {
                    0 => typed_call!(FAMILY, 0x0047_ebb0, set_flag_40(e, faction, 1)),
                    1 => typed_call!(FAMILY, 0x0047_ebd0, set_flag_20(e, faction, 1)),
                    2 => typed_call!(FAMILY, 0x0047_eb90, set_flag_10(e, faction, 1)),
                    _ => {}
                }
            }
        }
        node = actor_base_data::node_next(e, node);
    }
}

// Typed from 0047eb90
/// The faction's flag 0x10 set (`value` not 0) or cleared (`thiscall`, `RET 4`).
pub fn set_flag_10(e: &mut Engine, this: u32, value: u8) {
    e.call(FACTION_SET_FLAGS, &args![this, FACTION_FLAG_10, value]);
}

// Typed from 0047ebb0
/// The faction's flag 0x40 set (`value` not 0) or cleared (`thiscall`, `RET 4`).
pub fn set_flag_40(e: &mut Engine, this: u32, value: u8) {
    e.call(FACTION_SET_FLAGS, &args![this, FACTION_FLAG_40, value]);
}

// Typed from 0047ebd0
/// The faction's flag 0x20 set (`value` not 0) or cleared (`thiscall`, `RET 4`).
pub fn set_flag_20(e: &mut Engine, this: u32, value: u8) {
    e.call(FACTION_SET_FLAGS, &args![this, FACTION_FLAG_20, value]);
}

// Typed from 0047ebf0
/// Whether `faction` is the faction of an item of the list (null items skipped; `thiscall`,
/// `RET 4`).
pub fn has_faction(e: &mut Engine, this: u32, faction: u32) -> bool {
    let mut node = actor_base_data::faction_list_head(this);
    while node != 0 {
        let rank = actor_base_data::node_item(e, node);
        if rank != 0 && e.mem.u32(rank) == faction {
            return true;
        }
        node = actor_base_data::node_next(e, node);
    }
    false
}
