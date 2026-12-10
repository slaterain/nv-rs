//! One condition item's own code: its set-up for a function number, the function data clear, the
//! comparison value and operator accessors, the global flag, the byte swap and the evaluation
//! through the script function table.

use super::FAMILY;
use engine_core::ptr::Ptr;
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
