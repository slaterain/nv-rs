//! `BGSEntryPoint`'s functions (the Xbox PDB's `bgsentrypoint` source unit), each as the exe
//! does it.
//!
//! The function type's argument count and the function kind's handler are table reads done in
//! place; the list nodes are the leaves family's typed calls. The actor test, the debug message
//! and the handler are calls by address, and virtual calls stay through their slots.
//!
//! No floats.

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// The player reference (`011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The actor test that makes the player's perks apply (`00566950`).
const ACTOR_TEST: u32 = 0x0056_6950;
/// The entry point table: 16 bytes per entry point, its name (+0), the filter argument count
/// (byte +4) and the function type (byte +0xC).
const ENTRY_POINT_TABLE: u32 = 0x0119_6ee0;
const ENTRY_POINT_SIZE: u32 = 0x10;
/// The number of entry points the code accepts (below 0x4A).
const ENTRY_POINT_COUNT: i32 = 0x4a;
/// The function argument count per function type (a byte every 4 bytes).
const FUNCTION_ARGUMENT_COUNTS: u32 = 0x0119_7400;
/// The function table: 12 bytes per function kind, the handler at +0.
const FUNCTION_TABLE: u32 = 0x0119_7390;
/// The debug message function (`005b5e40`) and its strings.
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
const MESSAGE_FORMAT: u32 = 0x0104_58a4;
const MESSAGE_PARAMETERS: u32 = 0x0104_58f0;
const MESSAGE_ARGUMENTS: u32 = 0x0104_58e4;

// Typed from 005e5b30
/// The number of function arguments of a function type: the byte of the 4-byte table entry at
/// `01197400`.
pub fn function_argument_count(e: &mut Engine, function_type: u32) -> u8 {
    e.mem
        .u8(FUNCTION_ARGUMENT_COUNTS.wrapping_add(function_type.wrapping_mul(4)))
}

// Typed from 005e5b40
/// Runs the handler of a function kind: when the 12-byte entry of the table at `01197390` has a
/// handler, it gets the five other words (the third as its low byte).
pub fn run_function(
    e: &mut Engine,
    kind: u32,
    actor: u32,
    function_type: u32,
    count: u32,
    arguments: u32,
    function: u32,
) {
    let handler = e
        .mem
        .u32(FUNCTION_TABLE.wrapping_add(kind.wrapping_mul(0xc)));
    if handler != 0 {
        e.call(
            handler,
            &args![actor, function_type, count & 0xff, arguments, function],
        );
    }
}

// Typed from 005e58f0
/// `BGSEntryPoint::HandleEntryPoint` (cdecl with variable
/// arguments). For an actor and an entry point below 0x4A: the actor's (or,
/// when it is not the player and passes `00566950`, the player's) perk
/// entries for the entry point (its virtual `+0x4AC`; with JIP LN's
/// `uNPCPerks`, seam `0x5E592F`, a teammate's own). The extra words are
/// the entry point's filter arguments after the actor, then its function
/// type's arguments (counts from the tables). With every argument set, each
/// entry whose conditions pass (its virtual `+0` with the filters) runs its
/// function kind (virtual `+4`) on the arguments with its value (virtual
/// `+8`); otherwise the debug message gets "parameters" and the
/// filter count when the filters are all set, else "arguments" and the
/// function argument count, with the entry point's name.
pub fn handle_entry_point(e: &mut Engine, entry_point: u32, actor: Ptr, extra: &[u32]) {
    if actor.is_null() || entry_point as i32 >= ENTRY_POINT_COUNT {
        return;
    }
    let original = actor.addr();
    let mut owner = actor.addr();
    let mut forced = false;
    if owner != e.global::<u32>(PLAYER) && e.call(ACTOR_TEST, &args![owner]).bool() {
        forced = true;
        // JIP LN's O18 (`uNPCPerks`): an answer keeps the actor as the owner.
        let jip_keeps = e.jip_patches() & engine_core::extend::jip_patches::NPC_PERKS != 0
            && e.site(0x005e_592f, &[owner]).is_some();
        if !jip_keeps {
            owner = e.global::<u32>(PLAYER);
        }
    }
    let mut list = e
        .vcall(owner, 0x4ac, &args![entry_point & 0xff, u32::from(forced)])
        .u32();
    if list == 0 {
        return;
    }
    let first = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    if e.mem.u32(first) == 0 {
        return;
    }
    let actor = original;
    let entry = ENTRY_POINT_TABLE.wrapping_add(entry_point.wrapping_mul(ENTRY_POINT_SIZE));
    let filter_count = u32::from(e.mem.u8(entry + 4));
    let function_type = u32::from(e.mem.u8(entry + 0xc));
    let function_count = u32::from(typed_call!(
        FAMILY,
        0x005e_5b30,
        function_argument_count(e, function_type)
    ));
    // The extra words as the exe's variable argument list, then the two
    // local arrays (filters with the actor first, function arguments).
    let count = u32::try_from(extra.len()).unwrap_or(u32::MAX);
    let words = count.max(1) * 4;
    e.with_stack(words + 0x28 + 0x28, |e, block| {
        let varargs = block.addr();
        let mut offset = 0u32;
        for word in extra {
            e.mem.set_u32(varargs + offset, *word);
            offset += 4;
        }
        let filters = varargs + words;
        let arguments = filters + 0x28;
        e.mem.set_u32(filters, actor);
        let mut cursor = varargs;
        let mut filters_set = true;
        let mut index = 1u32;
        while index < filter_count {
            let value = e.mem.u32(cursor);
            cursor += 4;
            e.mem.set_u32(filters + 4 * index, value);
            if value == 0 {
                filters_set = false;
            }
            index += 1;
        }
        let mut arguments_set = true;
        let mut index = 0u32;
        while index < function_count {
            let value = e.mem.u32(cursor);
            cursor += 4;
            e.mem.set_u32(arguments + 4 * index, value);
            if value == 0 {
                arguments_set = false;
            }
            index += 1;
        }
        if filters_set && arguments_set {
            while list != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let perk_entry = e.mem.u32(item);
                if perk_entry != 0 && e.vcall(perk_entry, 0, &args![filter_count, filters]).bool() {
                    let value = e.vcall(perk_entry, 8, &args![]).u32();
                    let kind = u32::from(e.vcall(perk_entry, 4, &args![]).u8());
                    typed_call!(
                        FAMILY,
                        0x005e_5b40,
                        run_function(
                            e,
                            kind,
                            actor,
                            function_type,
                            function_count,
                            arguments,
                            value
                        )
                    );
                }
                list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
            }
            return;
        }
        let count = if filters_set {
            filter_count
        } else {
            function_count
        };
        let text = if filters_set {
            MESSAGE_PARAMETERS
        } else {
            MESSAGE_ARGUMENTS
        };
        let name = e.mem.u32(entry);
        e.call(DEBUG_MESSAGE, &args![MESSAGE_FORMAT, text, name, count]);
    });
}

/// The uniform form of [`handle_entry_point`]: the entry point, the actor, then the extra words.
pub fn handle_entry_point_words(e: &mut Engine, words: &[u32]) -> engine_core::abi::Ret {
    assert!(
        words.len() >= 2,
        "HandleEntryPoint needs 2 argument words, got {}",
        words.len()
    );
    handle_entry_point(e, words[0], Ptr::new(words[1]), &words[2..]);
    engine_core::abi::Ret::default()
}
