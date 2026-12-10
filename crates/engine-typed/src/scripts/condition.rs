//! One condition item's own code: its set-up for a function number, the function data clear, the
//! comparison value and operator accessors, the global flag, the byte swap and the evaluation
//! through the script function table.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The game's `memset` wrapper (`00403d30`, cdecl: destination, value, count).
const MEMSET: u32 = 0x0040_3d30;
/// `00526ac0` (`ECX` = global): the global's value, in `ST0`.
const GLOBAL_VALUE: u32 = 0x0052_6ac0;
/// The float the exe loads for the 0x1001 case (`01016410`).
const VALUE_0X1001: u32 = 0x0101_6410;
/// 1.0 (`FLD1`), as a float's bits.
const ONE_BITS: u32 = 0x3f80_0000;
/// The item's fields: flags (+0), the comparison word (+4), the function number (+8) and the
/// function data (+8, 0xc bytes).
const FLAGS: u32 = 0;
const COMPARISON: u32 = 4;
const FUNCTION_DATA: u32 = 8;
const FUNCTION_DATA_SIZE: u32 = 0x0c;
const FLAG_GLOBAL: u8 = 0x04;
/// The item's byte swap: the three words (`00401080`) and the function data (`00681110`).
const SWAP_WORD: u32 = 0x0040_1080;
const SWAP_FUNCTION_DATA: u32 = 0x0068_1110;
/// The run-on word getter (`00825c00`, `ECX` = item).
const RUN_ON: u32 = 0x0082_5c00;
/// The linked reference of the case-4 item (`00569b80`, `ECX` = reference).
const LINKED_REFERENCE: u32 = 0x0056_9b80;
/// The address of the function data (`00413f40`, `ECX` = item).
const FUNCTION_DATA_ADDRESS: u32 = 0x0041_3f40;
/// Whether a parameter takes the target in place of a missing form (`00682320`, cdecl:
/// function data, index).
const PARAMETER_TAKES_TARGET: u32 = 0x0068_2320;
/// The script function table's entry size (0x28) and its condition function (+0x20) and
/// reference-function byte (+0x10).
const FUNCTION_ENTRY_SIZE: u32 = 0x28;
const ENTRY_CONDITION_FUNCTION: u32 = 0x20;
const ENTRY_REFERENCE_FUNCTION: u32 = 0x10;
/// The comparison operator getter (`005ec060`, `ECX` = item), the comparison
/// (`00681050`, cdecl: operator, value, comparison value; floats as bits) and the function
/// number getter (`005eb680`, `ECX` = item).
const OPERATOR: u32 = 0x005e_c060;
const COMPARE: u32 = 0x0068_1050;
const FUNCTION_NUMBER: u32 = 0x005e_b680;
/// The opcode (number + 0x1000) whose failure with operator 2 or 3 sets the out byte, and the
/// opcode whose failure always sets it.
const OPCODE_0X104C: u32 = 0x104c;
const OPCODE_0X1193: u32 = 0x1193;

/// The bits an x87 `FLD qword` / `FSTP dword` pair leaves for `bits`: the value rounded to the
/// nearest float; a NaN keeps its sign and the top of its payload and comes back quiet.
#[allow(clippy::cast_possible_truncation)] // The bits are masked to a float's sign and payload.
fn double_to_float_bits(bits: u64) -> u32 {
    let value = f64::from_bits(bits);
    if value.is_nan() {
        let sign = ((bits >> 63) as u32) << 31;
        let payload = ((bits >> 29) as u32) & 0x007f_ffff;
        sign | 0x7fc0_0000 | payload
    } else {
        crate::native::to_float(value).to_bits()
    }
}

// Typed from 00681220
/// Sets the item up for a function number (`RET 4`; the item constructor passes 0x1048). A
/// number in 0x1000..0x1280 is taken as 0x1000 plus an index, one in 0..0x280 as the index (and
/// its 0x1000 form is used below); anything else does nothing. The index goes to
/// [`condition_set_function`]. Then, by the 0x1000 form: 0x1001 sets operator 4 and the float
/// at `01016410`; 0x106b operator 1 and 0.0; 0x10f7 stores 0x28 at +0xc, then operator 0 and
/// 1.0; 0x103e, 0x1040, 0x1043-0x1048, 0x105b, 0x1065-0x1067, 0x106a, 0x106f, 0x1070 and
/// 0x1136 operator 0 and 1.0; others nothing more.
pub fn condition_set_up(e: &mut Engine, this: Ptr, number: i32) {
    let mut index = number;
    let mut number = number;
    if (0x1000..0x1280).contains(&number) {
        index = number - 0x1000;
    } else if (0..0x280).contains(&number) {
        number += 0x1000;
    }
    if !(0..0x280).contains(&index) {
        return;
    }
    typed_call!(
        FAMILY,
        0x0068_1460,
        condition_set_function(e, this, index as u32)
    );
    match number {
        0x1001 => {
            typed_call!(FAMILY, 0x0068_1530, condition_set_operator(e, this, 4));
            let value = x87_quiet_bits(e.global::<u32>(VALUE_0X1001));
            typed_call!(
                FAMILY,
                0x0068_1500,
                condition_set_value(e, this, f32::from_bits(value))
            );
        }
        0x106b => {
            typed_call!(FAMILY, 0x0068_1530, condition_set_operator(e, this, 1));
            typed_call!(FAMILY, 0x0068_1500, condition_set_value(e, this, 0.0));
        }
        0x10f7 => {
            e.mem.set_u32(this.addr() + FUNCTION_DATA + 4, 0x28);
            typed_call!(FAMILY, 0x0068_1530, condition_set_operator(e, this, 0));
            typed_call!(
                FAMILY,
                0x0068_1500,
                condition_set_value(e, this, f32::from_bits(ONE_BITS))
            );
        }
        0x103e
        | 0x1040
        | 0x1043..=0x1048
        | 0x105b
        | 0x1065..=0x1067
        | 0x106a
        | 0x106f
        | 0x1070
        | 0x1136 => {
            typed_call!(FAMILY, 0x0068_1530, condition_set_operator(e, this, 0));
            typed_call!(
                FAMILY,
                0x0068_1500,
                condition_set_value(e, this, f32::from_bits(ONE_BITS))
            );
        }
        _ => {}
    }
}

// Typed from 00681460
/// Clears the item's function data (0xc bytes at +8, `memset`) and stores the low half of the
/// function number at +8.
pub fn condition_set_function(e: &mut Engine, this: Ptr, function: u32) {
    e.call(
        MEMSET,
        &args![this.addr() + FUNCTION_DATA, 0u32, FUNCTION_DATA_SIZE],
    );
    #[allow(clippy::cast_possible_truncation)]
    let number = function as u16;
    e.mem.set_u16(this.addr() + FUNCTION_DATA, number);
}

// Typed from 00681490
/// The item's comparison value (in `ST0`): with flag bit 2 set, the global's value
/// (`00526ac0`) or 0.0 without a global; otherwise the float at +4.
pub fn condition_value(e: &mut Engine, this: Ptr) -> f32 {
    if typed_call!(FAMILY, 0x0068_14e0, condition_uses_global(e, this)) {
        let global = e.mem.u32(this.addr() + COMPARISON);
        if global != 0 {
            e.call(GLOBAL_VALUE, &args![global]).f32()
        } else {
            0.0
        }
    } else {
        f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr() + COMPARISON)))
    }
}

// Typed from 006814e0
/// Whether the item's flag bit 2 is set: the comparison value is a global.
pub fn condition_uses_global(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + FLAGS) & FLAG_GLOBAL != 0
}

// Typed from 00681500
/// Stores the float as the item's comparison value at +4, unless flag bit 2 (a global) is set.
pub fn condition_set_value(e: &mut Engine, this: Ptr, value: f32) {
    if !typed_call!(FAMILY, 0x0068_14e0, condition_uses_global(e, this)) {
        e.mem
            .set_u32(this.addr() + COMPARISON, x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00681530
/// Stores the comparison operator (0 when it is not in 0..6) in bits 5-7 of the item's flag
/// byte.
pub fn condition_set_operator(e: &mut Engine, this: Ptr, operator: i32) {
    let operator = if (0..6).contains(&operator) {
        operator
    } else {
        0
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let bits = ((operator as u32) << 5) as u8;
    let flags = e.mem.u8(this.addr() + FLAGS) & 0x1f;
    e.mem.set_u8(this.addr() + FLAGS, flags | bits);
}

// Typed from 00681170
/// Swaps the byte order of an item: the words at +4, +0x18 and +0x14 (`00401080` with a zero
/// byte), then the function data at +8 (`00681110`).
pub fn condition_swap(e: &mut Engine, this: Ptr) {
    e.call(SWAP_WORD, &args![this.addr() + 0x04, 0u32]);
    e.call(SWAP_WORD, &args![this.addr() + 0x18, 0u32]);
    e.call(SWAP_WORD, &args![this.addr() + 0x14, 0u32]);
    e.call(SWAP_FUNCTION_DATA, &args![this.addr() + 0x08]);
}

// Typed from 00681600
/// Evaluates the condition item (three words: the subject reference, the target, the address
/// of an out byte; `RET 0xc`). The out byte is cleared first. The reference the function runs
/// on and the target, by the item's run-on word (`00825c00`):
/// - 1: swapped (the target runs it, the subject is the target);
/// - 2: the item's reference (+0x18), the target unchanged;
/// - 3: none, the target the subject; with a subject whose slot 0x100 says so, the result of
///   its slot 0x42c;
/// - 4: none, no target; with a subject, `00569b80` of it;
/// - otherwise the subject and the target.
///
/// The function's first parameter (function data +4), when 0 and `00682320` says parameter 0
/// takes it, becomes the target. Then, if the function's table entry has a condition function,
/// and either it is not a reference function or there is a reference, the function is called
/// (reference, first parameter, second parameter, the address of a double starting at 0.0); if
/// it returns nonzero, the double, as a float, is compared (`00681050` with the operator from
/// `005ec060`) with the comparison value: the global's (`00526ac0`) when the item has a global
/// (+4 nonzero and [`condition_uses_global`]), else the float at +4. The comparison's byte is
/// returned. When it fails, function number 0x4c with operator 2 or 3, or 0x193, sets the out
/// byte. Returns 0 when the function is not called or returns 0.
pub fn condition_evaluate(e: &mut Engine, this: Ptr, subject: u32, target: u32, out: Ptr) -> u8 {
    let mut result = 0u8;
    let mut runs_on = subject;
    let mut target = target;
    e.mem.set_u8(out.addr(), 0);
    match e.call(RUN_ON, &args![this]).u32() {
        1 => {
            runs_on = target;
            target = subject;
        }
        2 => runs_on = e.mem.u32(this.addr() + 0x18),
        3 => {
            runs_on = 0;
            target = subject;
            if subject != 0 && e.vcall(subject, 0x100, &args![]).u8() != 0 {
                runs_on = e.vcall(subject, 0x42c, &args![]).u32();
            }
        }
        4 => {
            runs_on = 0;
            target = 0;
            if subject != 0 {
                runs_on = e.call(LINKED_REFERENCE, &args![subject]).u32();
            }
        }
        _ => {}
    }
    let data = e.call(FUNCTION_DATA_ADDRESS, &args![this]).u32();
    let mut first = e.mem.u32(data + 4);
    if first == 0 && e.call(PARAMETER_TAKES_TARGET, &args![data, 0u32]).u8() != 0 {
        first = target;
    }
    // The table's start as the exe's immediates give it (moved by a built-in script extender).
    let entry = e
        .script_tables()
        .start
        .wrapping_add(u32::from(e.mem.u16(data)).wrapping_mul(FUNCTION_ENTRY_SIZE));
    let condition = e.mem.u32(entry + ENTRY_CONDITION_FUNCTION);
    if condition == 0 {
        return result;
    }
    if e.mem.u8(entry + ENTRY_REFERENCE_FUNCTION) != 0 && runs_on == 0 {
        return result;
    }
    let second = e.mem.u32(data + 8);
    let (called, value) = e.with_stack(8, |e, double| {
        e.mem.set_u64(double.addr(), 0);
        let called = e
            .call(condition, &args![runs_on, first, second, double])
            .u8();
        (called, e.mem.u64(double.addr()))
    });
    if called == 0 {
        return result;
    }
    let global = e.mem.u32(this.addr() + COMPARISON);
    let comparison =
        if global != 0 && typed_call!(FAMILY, 0x0068_14e0, condition_uses_global(e, this)) {
            let st0 = e.call(GLOBAL_VALUE, &args![global]).f64();
            double_to_float_bits(st0.to_bits())
        } else {
            x87_quiet_bits(global)
        };
    let value = double_to_float_bits(value);
    let operator = e.call(OPERATOR, &args![this]).u32();
    result = e.call(COMPARE, &args![operator, value, comparison]).u8();
    if result == 0 {
        let opcode = e
            .call(FUNCTION_NUMBER, &args![this])
            .u32()
            .wrapping_add(0x1000);
        if opcode == OPCODE_0X104C {
            if e.call(OPERATOR, &args![this]).u32() == 2
                || e.call(OPERATOR, &args![this]).u32() == 3
            {
                e.mem.set_u8(out.addr(), 1);
            }
        } else if opcode == OPCODE_0X1193 {
            e.mem.set_u8(out.addr(), 1);
        }
    }
    result
}

/// The item's run-on reference (+0x18), the function data's parameters (+0xc) and the item
/// size (0x1c).
const RUN_ON_REFERENCE: u32 = 0x18;
const PARAMS: u32 = 0xc;
const ITEM_SIZE: u32 = 0x1c;
/// `operator new` (`00401000`), a copy (`00401460`) and `memcmp` (`00ec4835`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const COPY_BYTES: u32 = 0x0040_1460;
const MEMCMP: u32 = 0x00ec_4835;
/// `TESFile::GetTESChunk` (`004726b0`) and the `CTDA` chunk tag.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const CHUNK_CTDA: u32 = 0x4144_5443;
/// The list append (`00905820`, `ECX` = head node, one stack word: the address of the item
/// pointer).
const LIST_APPEND: u32 = 0x0090_5820;
/// `005693d0(ECX = reference)`: a replacement for the reference argument when nonzero.
const REFERENCE_REPLACEMENT: u32 = 0x0056_93d0;
/// `005ec040(ECX = item)`: whether the item is joined to the next by OR.
const ITEM_IS_OR: u32 = 0x005e_c040;
/// `00413f40(ECX = item)`: the address of the item's function data.
const ITEM_FUNCTION_DATA: u32 = 0x0041_3f40;

// Typed from 00680910
/// `TESCondition::Save` (Xbox PDB): runs `TESConditionItem::Save` on every item of the list at
/// `this`, from the head until a null node or the empty end node.
pub fn condition_save(e: &mut Engine, this: Ptr) {
    let mut node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        e.call(0x0068_1840, &args![item]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00680960
/// `TESCondition::Load` (Xbox PDB): with a `file` whose current chunk is `CTDA`, allocates a
/// 0x1c-byte item (`operator new`, then [`condition_item_construct`]; null when the allocation
/// fails), has `TESConditionItem::Load` read it from the file, and appends it to the list at
/// `this`. Any other chunk, or no file, does nothing.
pub fn condition_load(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() {
        return;
    }
    if e.call(GET_TES_CHUNK, &args![file]).u32() != CHUNK_CTDA {
        return;
    }
    let memory = e.call(OPERATOR_NEW, &args![ITEM_SIZE]).u32();
    let item = if memory != 0 {
        typed_call!(
            FAMILY,
            0x0068_11e0,
            condition_item_construct(e, Ptr::new(memory))
        )
        .addr()
    } else {
        0
    };
    e.call(0x0068_1950, &args![item, file]);
    e.call(0x0067_e420, &args![this, item]);
}

// Typed from 00680a20
/// `TESCondition::InitItem` (Xbox PDB): runs `TESConditionItem::InitItem` with `owner` on every
/// item of the list at `this`, from the head until a null node or the empty end node.
pub fn condition_init_item(e: &mut Engine, this: Ptr, owner: u32) {
    let mut node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        e.call(0x0068_19e0, &args![item, owner]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00680a70
/// Unnamed in the engine map (the copy of a condition list): empties this list
/// (`00680fe0`), then for each item of `other` (while the node is not null and not the end) a
/// new 0x1C-byte item ([`condition_item_construct`], or null when the allocation fails) gets
/// the item's bytes ([`condition_item_copy`], given `second` too) and is added after this
/// list's node (`00905820`), which moves on when it has a next node.
pub fn condition_list_copy(e: &mut Engine, this: Ptr, other: u32, second: u32) {
    e.call(0x0068_0fe0, &args![this]);
    let mut mine = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let mut theirs = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
    while theirs != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs)) {
        let block = e.call(OPERATOR_NEW, &args![ITEM_SIZE]).u32();
        let item = if block != 0 {
            typed_call!(
                FAMILY,
                0x0068_11e0,
                condition_item_construct(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
            let source = e.mem.u32(source);
            typed_call!(
                FAMILY,
                0x0068_1590,
                condition_item_copy(e, Ptr::new(item), source, second)
            );
            e.call(LIST_APPEND, &args![mine, slot]);
        });
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine)) != 0 {
            mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine));
        }
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
    }
}

// Typed from 00680b70
/// Whether two condition lists differ: walks both lists in step; true as soon as `this` ends
/// before `other`, or a pair of items differs (`006815d0`); when `other` ends, true only when
/// `this` still has an item.
pub fn condition_lists_differ(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let mut mine = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let mut theirs = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
    loop {
        if theirs == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs)) {
            return mine != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, mine));
        }
        if mine == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, mine)) {
            return true;
        }
        let mine_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
        let mine_item = e.mem.u32(mine_slot);
        let theirs_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        let theirs_item = e.mem.u32(theirs_slot);
        if e.call(0x0068_15d0, &args![mine_item, theirs_item]).bool() {
            return true;
        }
        mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine));
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
    }
}

// Typed from 00680c30
/// `TESCondition::IsTrue` (Xbox PDB): [`condition_is_true_ov2`] with its two arguments, the
/// address of a byte of its own frame for the out flag (not read afterwards) and no filter.
pub fn condition_is_true(e: &mut Engine, this: Ptr, arg0: u32, reference: u32) -> bool {
    e.with_stack(4, |e, out_flag| {
        typed_call!(
            FAMILY,
            0x0068_0c60,
            condition_is_true_ov2(e, this, arg0, reference, out_flag, 0)
        )
    })
}

// Typed from 00680c60
/// `TESCondition::IsTrue_ov2` (Xbox PDB): evaluates the condition list at `this` (`RET
/// 0x10`, four stack words) and returns whether it holds. `arg0` and `reference` are handed
/// to each item (`reference` is first replaced by `005693d0(reference)` when that answers
/// nonzero); `out_flag` is a byte set while a failing item reports its own flag (or an OR group
/// fails without an all-false item) and cleared at the end when the list holds or an item
/// failed outright. With `filter` set, items whose function number is below 0x44, or above
/// 0x48 (except 0x174), are not evaluated and count as true.
///
/// An item joined by OR starts a group that runs to the next item that is not; the group is
/// true when any item is.
pub fn condition_is_true_ov2(
    e: &mut Engine,
    this: Ptr,
    arg0: u32,
    reference: u32,
    out_flag: Ptr,
    filter: u8,
) -> bool {
    let mut node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        e.mem.set_u8(out_flag.addr(), 0);
        return true;
    }
    let mut all_true = true;
    let mut current = false;
    let mut in_or_group = false;
    let mut or_flag = false;
    let mut or_all_false = false;
    e.mem.set_u8(out_flag.addr(), 0);
    let mut failed = false;
    let mut reference = reference;
    if reference != 0 {
        let replacement = e.call(REFERENCE_REPLACEMENT, &args![reference]).u32();
        if replacement != 0 {
            reference = replacement;
        }
    }
    e.with_stack(4, |e, local| {
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(slot);
            let mut skip = false;
            if filter != 0 {
                let function = e.call(ITEM_FUNCTION_DATA, &args![item]).u32();
                let function = i32::from(e.mem.u16(function));
                if function < 0x44 || (function > 0x48 && function != 0x174) {
                    skip = true;
                }
            }
            e.mem.set_u8(local.addr(), 0);
            if !in_or_group {
                if !e.call(ITEM_IS_OR, &args![item]).bool() {
                    current = if skip {
                        true
                    } else {
                        typed_call!(
                            FAMILY,
                            0x0068_1600,
                            condition_evaluate(e, Ptr::new(item), arg0, reference, local)
                        ) != 0
                    };
                    all_true = all_true && current;
                    if e.mem.u8(local.addr()) != 0 {
                        e.mem.set_u8(out_flag.addr(), 1);
                    } else if !current {
                        failed = true;
                    }
                } else {
                    current = typed_call!(
                        FAMILY,
                        0x0068_1600,
                        condition_evaluate(e, Ptr::new(item), arg0, reference, local)
                    ) != 0;
                    in_or_group = true;
                    or_all_false = false;
                    or_flag = e.mem.u8(local.addr()) != 0;
                    if !or_flag && !current {
                        or_all_false = true;
                    }
                }
            } else {
                if !current {
                    current = if skip {
                        skip
                    } else {
                        typed_call!(
                            FAMILY,
                            0x0068_1600,
                            condition_evaluate(e, Ptr::new(item), arg0, reference, local)
                        ) != 0
                    };
                    or_flag = or_flag || e.mem.u8(local.addr()) != 0;
                    if e.mem.u8(local.addr()) == 0 && !current {
                        or_all_false = true;
                    }
                }
                if !e.call(ITEM_IS_OR, &args![item]).bool() {
                    in_or_group = false;
                    all_true = all_true && current;
                    if !all_true {
                        if or_flag && !or_all_false {
                            e.mem.set_u8(out_flag.addr(), 1);
                        } else {
                            failed = true;
                        }
                    }
                }
            }
            if !all_true && !in_or_group && e.mem.u8(out_flag.addr()) == 0 {
                break;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    if in_or_group {
        all_true = all_true && current;
        if !all_true {
            if or_flag && !or_all_false {
                e.mem.set_u8(out_flag.addr(), 1);
            } else {
                failed = true;
            }
        }
    }
    if all_true || failed {
        e.mem.set_u8(out_flag.addr(), 0);
    }
    all_true
}

// Typed from 00680f70
/// `TESCondition::GetConditionItem` (Xbox PDB): the item at `index` of the list (counting
/// nodes until the list ends), or null.
pub fn condition_get_condition_item(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let mut position = 0i32;
    let mut node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        if position == index {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            return e.mem.u32(slot);
        }
        position = position.wrapping_add(1);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 006811e0
/// The condition item constructor: clears the item's 0x1c bytes (`memset`), stores 0 at +0x18,
/// hands 0x1048 to [`condition_set_up`] and returns `this`.
pub fn condition_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MEMSET, &args![this, 0u32, ITEM_SIZE]);
    e.mem.set_u32(this.addr() + RUN_ON_REFERENCE, 0);
    typed_call!(FAMILY, 0x0068_1220, condition_set_up(e, this, 0x1048));
    this
}

// Typed from 00681590
/// Unnamed in the engine map (the copy of a condition item): the 0x1C bytes of `source`
/// (through `006815c0`) into this item; the second word is not read.
pub fn condition_item_copy(e: &mut Engine, this: Ptr, source: u32, _unused_second: u32) {
    let from = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, source));
    e.call(COPY_BYTES, &args![this, from, ITEM_SIZE]);
}

// Typed from 006815d0
/// Unnamed in the engine map (whether two condition items differ): `memcmp` of `other`
/// (through `006815c0`) with this item over 0x1C bytes is non-zero.
pub fn condition_items_differ(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let theirs = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
    e.call(MEMCMP, &args![theirs, this, ITEM_SIZE]).u32() != 0
}

/// The script function table: its entry size and the word that is zero for a function that is
/// not a condition function.
const FUNCTION_ENTRY: u32 = 0x28;
const FUNCTION_ENTRY_CONDITION: u32 = 0x20;

/// The `CommandInfo` record of function `number` (the table's start, moved by a built-in
/// script extender, plus the number's entry).
fn function_entry(e: &Engine, number: u32) -> u32 {
    e.script_tables()
        .start
        .wrapping_add(number.wrapping_mul(FUNCTION_ENTRY))
}

/// The item's run-on reference id, adjusted to the owner's file, looked up and cast; a warning
/// when nothing is found. The same for the comparison global. The fields are +0x18 and +4.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_RUN_ON_REF: u32 = 0x0118_41cc;
const TYPE_GLOBAL: u32 = 0x0118_3ad4;
const TYPE_OWNER_0X46: u32 = 0x0118_4738;
/// `TESForm::GetFile` (`00484e60`), `AddCompileIndex` (`00485d50`) and the lookup
/// (`004839c0`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// The file-index word the exe passes (-1).
const ANY_FILE: u32 = 0xffff_ffff;
/// `__RTDynamicCast` (`00ec43fb`), the script log (`005b5e40`), the form type (`00401170`),
/// the form type string (`00440e30`), the file name part (`00891170`) and the function number
/// getter (`005eb680`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const LOG_WARNING: u32 = 0x005b_5e40;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_STRING: u32 = 0x0044_0e30;
const FILE_NAME: u32 = 0x0089_1170;
/// `TESTopic::GetOwnerTopic` (`0061a310`), `00619d00` (topic, one word: the topic info; the
/// quest), the `BSString` constructor (`004037b0`) and destructor (`004037d0`),
/// `TESTopicInfo::GetInfoDisplayText` (`0061e2b0`), `sprintf` (`00ec623a`) and `_snprintf`
/// (`00eca38d`).
const GET_OWNER_TOPIC: u32 = 0x0061_a310;
const TOPIC_QUEST: u32 = 0x0061_9d00;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const GET_INFO_DISPLAY_TEXT: u32 = 0x0061_e2b0;
const SPRINTF: u32 = 0x00ec_623a;
const SNPRINTF: u32 = 0x00ec_a38d;
/// The topic-info owner type and the description buffer size.
const OWNER_TYPE_0X46: u32 = 0x46;
const DESCRIPTION_SIZE: u32 = 0x410;
/// The empty string at `01011584`.
const EMPTY_STRING: u32 = 0x0101_1584;
/// The warning formats.
const FORMAT_TOPIC_INFO: u32 = 0x0104_cae0;
const FORMAT_FORM: u32 = 0x0106_9440;
const FORMAT_NO_REFERENCE_OWNER: u32 = 0x0106_94b0;
const FORMAT_NO_REFERENCE: u32 = 0x0106_9458;
const FORMAT_NOT_A_CONDITION: u32 = 0x0106_93d8;
const FORMAT_NO_GLOBAL: u32 = 0x0106_9378;

/// The owner description both warnings of `TESConditionItem::InitItem` build into `buffer`
/// (the exe's two copies differ only in `sprintf` against `_snprintf` with 0x410).
fn describe_owner(e: &mut Engine, owner: u32, buffer: Ptr, bounded: bool) {
    let print = |e: &mut Engine, rest: &[u32]| {
        let mut words = vec![buffer.addr()];
        if bounded {
            words.push(DESCRIPTION_SIZE);
        }
        words.extend_from_slice(rest);
        e.call(if bounded { SNPRINTF } else { SPRINTF }, &words);
    };
    if e.call(FORM_TYPE, &args![owner]).u32() == OWNER_TYPE_0X46 {
        let info = e
            .call(
                DYNAMIC_CAST,
                &args![owner, 0u32, TYPE_TES_FORM, TYPE_OWNER_0X46, 0u32],
            )
            .u32();
        let topic = e.call(GET_OWNER_TOPIC, &args![info]).u32();
        let quest = if topic != 0 {
            e.call(TOPIC_QUEST, &args![topic, info]).u32()
        } else {
            0
        };
        e.with_stack(8, |e, text| {
            e.call(STRING_CONSTRUCT, &args![text]);
            e.call(GET_INFO_DISPLAY_TEXT, &args![info, text, 0u32]);
            let topic_id = if topic != 0 {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, topic))
            } else {
                0
            };
            let topic_name = if topic != 0 {
                e.vcall(topic, 0x130, &args![]).u32()
            } else {
                EMPTY_STRING
            };
            let quest_id = if quest != 0 {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest))
            } else {
                0
            };
            let quest_name = if quest != 0 {
                e.vcall(quest, 0x138, &args![]).u32()
            } else {
                EMPTY_STRING
            };
            let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
            let info_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, info));
            print(
                e,
                &[
                    FORMAT_TOPIC_INFO,
                    info_id,
                    chars,
                    quest_name,
                    quest_id,
                    topic_name,
                    topic_id,
                ],
            );
            e.call(STRING_DESTRUCT, &args![text]);
        });
    } else {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        let name = e.vcall(owner, 0x130, &args![]).u32();
        let string = e.call(FORM_STRING, &args![owner]).u32();
        print(e, &[FORMAT_FORM, string, name, id]);
    }
}

// Typed from 00681840
/// `TESConditionItem::Save` (Xbox PDB): writes the item as a `CTDA` chunk. A copy of the
/// 0x1c bytes is saved, with every nonzero parameter the function declares a form
/// (`006822a0`) replaced by its form id, the global (when flag bit 2 is set) and the run-on
/// reference too; the copy is byte-swapped around `__AddChunkData` when `00401500` says so.
///
/// The copy sits in the game's frame below the function data pointer and the parameter
/// count, as in the exe, so a count above 2 reaches them.
pub fn condition_item_save(e: &mut Engine, this: Ptr) {
    e.with_stack(0x24, |e, copy| {
        e.call(COPY_BYTES, &args![copy, this, ITEM_SIZE]);
        let function = e.call(ITEM_FUNCTION_DATA, &args![this]).u32();
        e.mem.set_u32(copy.addr() + ITEM_SIZE, function);
        let count = e.call(0x0068_2270, &args![function]).u32();
        e.mem.set_u32(copy.addr() + 0x20, count);
        let mut index: i32 = 0;
        while index < e.mem.u32(copy.addr() + 0x20) as i32 {
            let is_form = e
                .call(
                    0x0068_22a0,
                    &args![e.mem.u32(copy.addr() + ITEM_SIZE), index],
                )
                .u8();
            if is_form != 0 {
                #[allow(clippy::cast_sign_loss)]
                let at = index as u32;
                let slot = copy
                    .addr()
                    .wrapping_add(PARAMS)
                    .wrapping_add(at.wrapping_mul(4));
                let param = e.mem.u32(slot);
                if param != 0 {
                    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, param));
                    e.mem.set_u32(slot, id);
                }
            }
            index += 1;
        }
        if typed_call!(FAMILY, 0x0068_14e0, condition_uses_global(e, this)) {
            let global = e.mem.u32(this.addr() + COMPARISON);
            if global != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, global));
                e.mem.set_u32(copy.addr() + COMPARISON, id);
            }
        }
        let run_on = e.mem.u32(this.addr() + RUN_ON_REFERENCE);
        if run_on != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, run_on));
            e.mem.set_u32(copy.addr() + RUN_ON_REFERENCE, id);
        }
        if e.call(0x0040_1500, &args![]).u8() != 0 {
            typed_call!(
                FAMILY,
                0x0068_1170,
                condition_swap(e, Ptr::new(copy.addr()))
            );
        }
        e.call(0x0048_5990, &args![CHUNK_CTDA, copy, ITEM_SIZE]);
        if e.call(0x0040_1500, &args![]).u8() != 0 {
            typed_call!(
                FAMILY,
                0x0068_1170,
                condition_swap(e, Ptr::new(copy.addr()))
            );
        }
    });
}

// Typed from 00681950
/// `TESConditionItem::Load` (Xbox PDB): with a `file` whose current chunk is `CTDA`, reads the
/// chunk's 0x1c bytes into the item and swaps them when the file is stored the other way
/// round. Then, with or without a file, flag bit 1 becomes `eObject` 1 and flag bit 3
/// `eObject` 2 (`00600ab0`), each bit cleared.
pub fn condition_item_load(e: &mut Engine, this: Ptr, file: Ptr) {
    if !file.is_null() && e.call(0x0047_26b0, &args![file]).u32() == CHUNK_CTDA {
        e.call(0x0047_2890, &args![file, this, ITEM_SIZE]);
        if e.call(0x0040_1680, &args![file]).u8() != 0 {
            typed_call!(FAMILY, 0x0068_1170, condition_swap(e, this));
        }
    }
    if e.mem.u8(this.addr()) & 0x02 != 0 {
        e.call(0x0060_0ab0, &args![this, 1u32]);
        let flags = e.mem.u8(this.addr());
        e.mem.set_u8(this.addr(), flags & 0xfd);
    }
    if e.mem.u8(this.addr()) & 0x08 != 0 {
        e.call(0x0060_0ab0, &args![this, 2u32]);
        let flags = e.mem.u8(this.addr());
        e.mem.set_u8(this.addr(), flags & 0xf7);
    }
}

// Typed from 006819e0
/// `TESConditionItem::InitItem` (Xbox PDB): resolves the item after loading, for `owner`. The
/// parameters go through `00681fb0`; a run-on reference id is made file-relative
/// (`AddCompileIndex` with the owner's file), looked up and cast, and a warning is written
/// when nothing is found (naming the owner, or "UNKNOWN owner" without one). When the function
/// table marks the item's function as no condition function, a warning names the owner, its
/// file and the function. With flag bit 2 set, the comparison global's id is resolved the same
/// way, with a warning when it is missing.
pub fn condition_item_init_item(e: &mut Engine, this: Ptr, owner: u32) {
    let function = e.call(ITEM_FUNCTION_DATA, &args![this]).u32();
    e.call(0x0068_1fb0, &args![owner, function]);
    let run_on = e.mem.u32(this.addr() + RUN_ON_REFERENCE);
    if run_on != 0 {
        e.with_stack(4, |e, id_slot| {
            e.mem.set_u32(id_slot.addr(), run_on);
            let file = e.call(FORM_GET_FILE, &args![owner, ANY_FILE]).u32();
            e.call(FORM_ADD_COMPILE_INDEX, &args![id_slot, file]);
            let form = e.call(LOOKUP_FORM, &args![e.mem.u32(id_slot.addr())]).u32();
            let cast = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, TYPE_TES_FORM, TYPE_RUN_ON_REF, 0u32],
                )
                .u32();
            e.mem.set_u32(this.addr() + RUN_ON_REFERENCE, cast);
            if e.mem.u32(this.addr() + RUN_ON_REFERENCE) == 0 {
                let id = e.mem.u32(id_slot.addr());
                if owner != 0 {
                    let owner_id =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
                    let name = e.vcall(owner, 0x130, &args![]).u32();
                    let string = e.call(FORM_STRING, &args![owner]).u32();
                    e.call(
                        LOG_WARNING,
                        &args![FORMAT_NO_REFERENCE_OWNER, id, string, name, owner_id],
                    );
                } else {
                    e.call(LOG_WARNING, &args![FORMAT_NO_REFERENCE, id]);
                }
            }
        });
    }
    let number = e.call(FUNCTION_NUMBER, &args![this]).u32();
    let entry = function_entry(e, number);
    if e.mem.u32(entry.wrapping_add(FUNCTION_ENTRY_CONDITION)) == 0 {
        e.with_stack(DESCRIPTION_SIZE, |e, buffer| {
            describe_owner(e, owner, buffer, false);
            let number = e.call(FUNCTION_NUMBER, &args![this]).u32();
            let entry = function_entry(e, number);
            let function_name = e.mem.u32(entry);
            let file = e.call(FORM_GET_FILE, &args![owner, ANY_FILE]).u32();
            let file_name = e.call(FILE_NAME, &args![file]).u32();
            e.call(
                LOG_WARNING,
                &args![FORMAT_NOT_A_CONDITION, buffer, file_name, function_name],
            );
        });
    }
    if typed_call!(FAMILY, 0x0068_14e0, condition_uses_global(e, this))
        && e.mem.u32(this.addr() + COMPARISON) != 0
    {
        e.with_stack(4, |e, id_slot| {
            let global = e.mem.u32(this.addr() + COMPARISON);
            e.mem.set_u32(id_slot.addr(), global);
            let file = e.call(FORM_GET_FILE, &args![owner, ANY_FILE]).u32();
            e.call(FORM_ADD_COMPILE_INDEX, &args![id_slot, file]);
            let form = e.call(LOOKUP_FORM, &args![e.mem.u32(id_slot.addr())]).u32();
            let cast = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, TYPE_TES_FORM, TYPE_GLOBAL, 0u32],
                )
                .u32();
            e.mem.set_u32(this.addr() + COMPARISON, cast);
            if e.mem.u32(this.addr() + COMPARISON) == 0 {
                e.with_stack(DESCRIPTION_SIZE, |e, buffer| {
                    describe_owner(e, owner, buffer, true);
                    let id = e.mem.u32(id_slot.addr());
                    e.call(LOG_WARNING, &args![FORMAT_NO_GLOBAL, id, buffer]);
                });
            }
        });
    }
}
