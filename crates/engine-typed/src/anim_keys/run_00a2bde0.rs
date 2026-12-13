//! The animation unit at `00a2bde0`: the animation key tables' one-shot registrations, the TCB
//! rotation and float keys (constructor, equal, copy, array, load, save, insert and the tangent
//! maths), the 8-byte, colour and position key arrays' plumbing, and the animation unit's
//! start-up and exit. The source is the translations of `NiAnimation/run_00a2bde0`; stage 1, the
//! keys stay in guest memory and each function stays registered at its exe address.
//!
//! **Floats.** These run wherever animations are loaded and updated, main and the AI threads
//! ([`Threads::Both`](engine_core::typed::Threads)). The key tables and the unit's lifetime are
//! integer work; the key maths keeps the exact x87 helpers, as [`super`]'s docs say for the code
//! that runs at load time rather than every frame.

use super::FAMILY;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, Engine};

/// The memory manager singleton and its `Allocate` / `Deallocate` (`thiscall`, the size / the
/// block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The compiler's array constructor iterator (`stdcall`, (array, element size, count,
/// constructor)).
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
/// `00a3d5d0` (`cdecl`, (time, keys, count, &index, key size)): the index a new key goes at, false
/// when one with that time exists.
const INSERT_POSITION: u32 = 0x00a3_d5d0;
/// `_memcpy` (`cdecl`, (destination, source, bytes)).
const MEMCPY: u32 = 0x00ec_44d0;

/// The 4-byte stream reads and writes of the key load and save functions: a `NiStream`'s input
/// (+0x24c) and output (+0x250) `NiBinaryStream`, whose position is +4, whose read function is
/// +8 and write function +0xc, and the byte-count word the call takes.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 4;
const STREAM_READ: u32 = 8;
const STREAM_WRITE: u32 = 0xc;

/// The key loaders the array builders and loaders run first (`thiscall`, the stream):
/// `00a29640` for the rotation keys, `00a26eb0` for the float keys, `00a29580` for the 8-byte
/// keys.
const ROTATION_KEY_LOAD_BASE: u32 = 0x00a2_9640;
const FLOAT_KEY_LOAD_BASE: u32 = 0x00a2_6eb0;
const SMALL_KEY_LOAD: u32 = 0x00a2_9580;
/// `00a28ab0` (`cdecl`, (keys, count, stride)): run on the keys before their tangents, and after
/// an insert.
const KEYS_PREPARE: u32 = 0x00a2_8ab0;
/// `00a351d0` (`thiscall`, five words, `RET 0x14`; unit `NiAnimation/nicontrollersequence`):
/// the sequence morph.
const SEQUENCE_MORPH: u32 = 0x00a3_51d0;

/// The quaternion helpers the tangent maths calls: `00a6db50` (`thiscall`, four floats, `RET
/// 0x10`) sets a quaternion; `NiQuaternion::UnitInverse` (`00a6dc00`, `cdecl` (result,
/// quaternion)), the product (`00a2bcf0`, `thiscall` (result, right)), `00a6dc90` (`cdecl`
/// (result, quaternion); a logarithm by its use), `00a2bc90` (`cdecl` (result, float,
/// quaternion); a scaling by its use), `00a6db70` and `00a6dba0` (`thiscall` (result, right); a
/// sum and a difference by their use) and `00a88970` (`cdecl` (result, quaternion); an
/// exponential by its use).
const QUATERNION_SET: u32 = 0x00a6_db50;
const QUATERNION_UNIT_INVERSE: u32 = 0x00a6_dc00;
const QUATERNION_PRODUCT: u32 = 0x00a2_bcf0;
const QUATERNION_LOG: u32 = 0x00a6_dc90;
const QUATERNION_SCALE: u32 = 0x00a2_bc90;
const QUATERNION_SUM: u32 = 0x00a6_db70;
const QUATERNION_DIFFERENCE: u32 = 0x00a6_dba0;
const QUATERNION_EXP: u32 = 0x00a8_8970;

/// The float 0.5 (`.rdata`) the rotation tangents are halved by.
const HALF_FLOAT: u32 = 0x0101_6248;
/// The doubles 0.5 (`01011588`) and 2.0 (`01011590`) of the float key tangents.
const HALF_DOUBLE: u32 = 0x0101_1588;
const TWO_DOUBLE: u32 = 0x0101_1590;

/// The value functions of the key types (`cdecl`, (time, keys, type, count, size); the float
/// keys' in ST0, the one-byte keys' in `AL`) and the ones of position (`00a276a0`) and rotation
/// (`00a289b0`, (result, ...)) keys.
const FLOAT_KEY_VALUE: u32 = 0x00a2_6d70;
const POS_KEY_VALUE: u32 = 0x00a2_76a0;
const ROT_KEY_VALUE: u32 = 0x00a2_89b0;
const COLOR_KEY_VALUE: u32 = 0x00a2_98f0;
const BYTE_KEY_VALUE: u32 = 0x00a2_9470;
/// The single-key save functions (`cdecl`, (stream, key)) of the float (`00a26ef0`), position
/// (`00a27450`), rotation (`00a28720`), one-byte (`00a295f0`) and colour (`00a29660`) keys.
const FLOAT_KEY_SAVE: u32 = 0x00a2_6ef0;
const POS_KEY_SAVE: u32 = 0x00a2_7450;
const ROT_KEY_SAVE: u32 = 0x00a2_8720;
const BYTE_KEY_SAVE: u32 = 0x00a2_95f0;
const COLOR_KEY_SAVE: u32 = 0x00a2_9660;
/// The base equal functions (`cdecl`, two keys) of the float (`00a26b00`: time and value),
/// rotation (`00a28a80`: time and quaternion) and one-byte keys (`00a291a0`: time and byte),
/// and the four-float comparison (`00a92660`, `thiscall`, the other floats).
const FLOAT_KEYS_EQUAL: u32 = 0x00a2_6b00;
const ROT_KEYS_EQUAL: u32 = 0x00a2_8a80;
const BYTE_KEYS_EQUAL: u32 = 0x00a2_91a0;
const FOUR_FLOATS_EQUAL: u32 = 0x00a9_2660;

/// `InterlockedDecrement` (KERNEL32.DLL import slot) and the empty `NiFixedString`'s data pointer
/// (`0109b220`).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

/// The list the animation unit's exit empties (head `011f3e7c`, a word cleared with it at
/// `011f3e80`).
const LIST_HEAD: u32 = 0x011f_3e7c;
const LIST_COUNT: u32 = 0x011f_3e80;

/// The loader registration the animation start-up makes: `00a64900` (`cdecl`, two words,
/// `NiStream::RegisterLoader`: a class name and its creation function), `00a64920` (`cdecl`, one
/// word: a post-processing function), the step `00a2d8a0` ends with by a jump (`00a421c0`), the
/// byte `011f369d` set while the loaders are registered, and the unregister calls of the exit
/// function (`00a63520`, `00a63540`, then `00a42230` and `00a56df0`).
const REGISTER_LOADER: u32 = 0x00a6_4900;
const REGISTER_POST_PROCESS: u32 = 0x00a6_4920;
const LOADER_NEXT_STEP: u32 = 0x00a4_21c0;
const LOADERS_REGISTERED: u32 = 0x011f_369d;
const UNREGISTER_LOADER: u32 = 0x00a6_3520;
const UNREGISTER_POST_PROCESS: u32 = 0x00a6_3540;
const LOADER_EXIT_STEP: u32 = 0x00a4_2230;
const LOADER_EXIT_FINAL: u32 = 0x00a5_6df0;
/// The animation unit's start-up registration (`00aa2080`, `cdecl`, two words): the functions
/// `00a2d8a0` and `00a2de70`, made once, when the counter at `011f36a0` goes from 0 to 1.
const START_UP_REGISTER: u32 = 0x00aa_2080;
const START_UP_COUNT: u32 = 0x011f_36a0;

/// The class registrations `00a2d8a0` makes, in order: (class name string, creation function).
const ANIMATION_LOADERS: [(u32, u32); 71] = [
    (0x0109_6060, 0x00a5_6b30),
    (0x0109_603c, 0x00a3_9700),
    (0x0109_6024, 0x00a5_65c0),
    (0x0109_6008, 0x00a5_5ff0),
    (0x0109_5fec, 0x00a4_0580),
    (0x0109_5fd0, 0x00a5_5a80),
    (0x0109_5fb0, 0x00a5_5470),
    (0x0109_5f90, 0x00a4_09d0),
    (0x0109_5f7c, 0x00a5_5300),
    (0x0109_5f70, 0x00a5_37f0),
    (0x0109_5f5c, 0x00a5_3500),
    (0x0109_5f40, 0x00a5_2fe0),
    (0x0109_5f2c, 0x00a5_2b60),
    (0x0109_5f1c, 0x00a5_1e10),
    (0x0109_5f00, 0x00a5_1c60),
    (0x0109_5ee0, 0x00a5_18f0),
    (0x0109_5ec0, 0x00a5_1620),
    (0x0109_5ea0, 0x00a5_13c0),
    (0x0109_5e7c, 0x00a5_0f00),
    (0x0109_5e60, 0x00a5_0ad0),
    (0x0109_5e44, 0x00a5_0840),
    (0x0109_5e24, 0x00a5_0180),
    (0x0109_5e18, 0x00a3_d150),
    (0x0109_5dfc, 0x00a4_fac0),
    (0x0109_5de8, 0x00a3_c130),
    (0x0109_5dd4, 0x00a2_f6c0),
    (0x0109_5dbc, 0x00a3_26c0),
    (0x0109_5da8, 0x00a4_f970),
    (0x0109_5d9c, 0x00a3_cd00),
    (0x0109_5d80, 0x00a4_11f0),
    (0x0109_5d6c, 0x00a3_c570),
    (0x0109_5d50, 0x00a4_f000),
    (0x0109_5d2c, 0x00a4_ecd0),
    (0x0109_5d14, 0x00a3_b550),
    (0x0109_5cfc, 0x00a3_6810),
    (0x0109_5cec, 0x00a4_e040),
    (0x0109_5cd8, 0x00a4_db60),
    (0x0109_5cc0, 0x00a4_d500),
    (0x0109_5ca8, 0x00a4_d0d0),
    (0x0109_5c94, 0x00a4_cde0),
    (0x0109_5c7c, 0x00a4_c5a0),
    (0x0109_5c60, 0x00a4_b790),
    (0x0109_5c54, 0x00a4_15a0),
    (0x0109_5c30, 0x00a3_0330),
    (0x0109_5c1c, 0x00a4_b270),
    (0x0109_5c08, 0x00a3_f4b0),
    (0x0109_5bf0, 0x00a4_9a30),
    (0x0109_5be4, 0x00a4_9020),
    (0x0109_5bc8, 0x00a4_8d70),
    (0x0109_5bb4, 0x00a4_8750),
    (0x0109_5ba8, 0x00a4_8110),
    (0x0109_5b9c, 0x00a4_7f20),
    (0x0109_5b84, 0x00a4_7380),
    (0x0109_5b74, 0x00a4_7150),
    (0x0109_5b60, 0x00a4_6b70),
    (0x0109_5b40, 0x00a4_6950),
    (0x0109_5b28, 0x00a3_6810),
    (0x0109_5b18, 0x00a4_e040),
    (0x0109_5b00, 0x00a4_03f0),
    (0x0109_5af0, 0x00a4_5f50),
    (0x0109_5ae4, 0x00a4_4ff0),
    (0x0109_5ad4, 0x00a4_4f10),
    (0x0109_5ac8, 0x00a4_4940),
    (0x0109_5ab8, 0x00a4_4380),
    (0x0109_5aa8, 0x00a4_3fb0),
    (0x0109_5a88, 0x00a4_3e40),
    (0x0109_5a6c, 0x00a4_3370),
    (0x0109_5a4c, 0x00a4_2f90),
    (0x0109_5a28, 0x00a3_59d0),
    (0x0109_5a10, 0x00a4_2ee0),
    (0x0109_5a04, 0x00a5_37f0),
];

/// `count * size + 4`, the size of a counted array, all ones when either step overflows.
fn key_array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size).saturating_add(4)
}

/// The array functions' shared body: `count` keys of `size` bytes from the memory manager (the
/// count in the word before them), built by the array constructor iterator with `constructor`
/// when there is one. Answers the keys (0 when the allocation fails).
fn alloc_keys(e: &mut Engine, count: u32, size: u32, constructor: Option<u32>) -> u32 {
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, key_array_bytes(count, size)],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    if let Some(constructor) = constructor {
        e.call(
            VECTOR_CONSTRUCT,
            &args![block.wrapping_add(4), size, count, constructor],
        );
    }
    block.wrapping_add(4)
}

/// The insert functions' shared body (`cdecl`, (time, &keys, &count)): when `00a3d5d0` finds a
/// free index for `time` (else false), a new array of `count + 1` keys (as [`alloc_keys`]), the
/// keys before the index and those from it copied around the new one (`_memcpy`), the new key's
/// time (through the x87 stack) and the `value_bytes` bytes after it from the buffer `value`
/// fills, the count one up, the old block given back (when not 0) and the new keys stored.
#[allow(clippy::too_many_arguments)]
fn insert_key(
    e: &mut Engine,
    time: f32,
    keys_at: u32,
    count_at: u32,
    size: u32,
    constructor: Option<u32>,
    value_bytes: u32,
    value: &mut dyn FnMut(&mut Engine, u32, u32, u32, u32),
) -> bool {
    let time_bits = x87_quiet_bits(time.to_bits());
    let old = e.mem.u32(keys_at);
    e.with_stack(4 + value_bytes.next_multiple_of(4), |e, local| {
        let index_at = local.addr();
        let value_at = index_at + 4;
        let count = e.mem.u32(count_at);
        if !e
            .call(
                INSERT_POSITION,
                &args![time_bits, old, count, index_at, size],
            )
            .bool()
        {
            return false;
        }
        let grown = e.mem.u32(count_at).wrapping_add(1);
        let new = alloc_keys(e, grown, size, constructor);
        let index = e.mem.u32(index_at);
        let before = index.wrapping_mul(size);
        e.call(MEMCPY, &args![new, old, before]);
        let count = e.mem.u32(count_at);
        if count > index {
            e.call(
                MEMCPY,
                &args![
                    new.wrapping_add(before).wrapping_add(size),
                    old.wrapping_add(before),
                    (count - index).wrapping_mul(size)
                ],
            );
        }
        let count = e.mem.u32(count_at);
        value(e, time_bits, old, count, value_at);
        let key = new.wrapping_add(e.mem.u32(index_at).wrapping_mul(size));
        e.mem.set_u32(key, time_bits);
        for byte in 0..value_bytes {
            let value = e.mem.u8(value_at + byte);
            e.mem.set_u8(key.wrapping_add(4).wrapping_add(byte), value);
        }
        let count = e.mem.u32(count_at);
        e.mem.set_u32(count_at, count.wrapping_add(1));
        if old != 0 {
            e.call(
                MEMORY_DEALLOCATE,
                &args![MEMORY_MANAGER, old.wrapping_sub(4)],
            );
        }
        e.mem.set_u32(keys_at, new);
        true
    })
}

/// Writes `size` bytes from `source` to the stream's output, the byte-count word at `count` set
/// to `size` first.
fn stream_write(e: &mut Engine, stream: u32, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let function = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![output, source, size, count, 1u32])
        .u32();
    let position = e
        .mem
        .u32(output.wrapping_add(STREAM_POSITION))
        .wrapping_add(done);
    e.mem
        .set_u32(output.wrapping_add(STREAM_POSITION), position);
}

/// Reads 4 bytes from the stream's input into `destination`, the byte-count word at `count` set
/// to 4 first (the input's read function, then its position advanced by the answer).
fn read_word(e: &mut Engine, stream: u32, destination: u32, count: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let function = e.mem.u32(input.wrapping_add(STREAM_READ));
    e.mem.set_u32(count, 4);
    let done = e
        .call(function, &args![input, destination, 4u32, count, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(STREAM_POSITION),
        position.wrapping_add(done),
    );
}

/// `count` keys of `size` bytes saved one by one by `save` (`cdecl`, (stream, key)).
fn save_keys(e: &mut Engine, save: u32, stream: u32, keys: u32, count: u32, size: u32) {
    let mut key = keys;
    for _ in 0..count {
        e.call(save, &args![stream, key]);
        key = key.wrapping_add(size);
    }
}

/// The 4-byte words at `offsets` of `key` written to the stream, one shared byte-count word.
fn write_words(e: &mut Engine, stream: u32, key: u32, offsets: [u32; 3]) {
    e.with_stack(4, |e, count| {
        for offset in offsets {
            stream_write(e, stream, key.wrapping_add(offset), 4, count.addr());
        }
    });
}

/// Whether the floats at `offsets` of the two keys are equal as `FUCOMPP` sees them (NaN
/// unequal).
fn floats_equal(e: &Engine, first: u32, second: u32, offsets: &[u32]) -> bool {
    offsets.iter().all(|&offset| {
        x87_load32(e.mem.u32(second.wrapping_add(offset)))
            == x87_load32(e.mem.u32(first.wrapping_add(offset)))
    })
}

/// The copy functions' shared body: the `size / 4` words of `source` to `dest` in order, the
/// words at `floats` through the x87 stack (`FLD`/`FSTP`), the others moved.
fn copy_key(e: &mut Engine, dest: u32, source: u32, size: u32, floats: &[u32]) {
    for offset in (0..size).step_by(4) {
        let bits = e.mem.u32(source.wrapping_add(offset));
        let bits = if floats.contains(&offset) {
            x87_quiet_bits(bits)
        } else {
            bits
        };
        e.mem.set_u32(dest.wrapping_add(offset), bits);
    }
}

/// The release of a reference-counted pointer at `at` and the `NiFixedString` after it, as
/// `00a2dd10` and the array path of `00a2dd70` inline it: the object's count (+4) down
/// (`InterlockedDecrement`), its deleting function (vtable +4) at zero, the pointer cleared; the
/// string's count (8 bytes before its data) down unless it is the empty string; then the pointer
/// (now 0) is checked once more the same way.
fn release_pointer_and_name(e: &mut Engine, at: u32) {
    let object = e.mem.u32(at);
    if object != 0 {
        if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
        {
            e.vcall(object, 4, &[]);
        }
        e.mem.set_u32(at, 0);
    }
    let name = e.mem.u32(at.wrapping_add(4));
    if name != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    let object = e.mem.u32(at);
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &[]);
    }
}

/// Allocates a counted array of `count` elements of `size` bytes from the memory manager and
/// answers the first element (0 when the allocation failed).
fn allocate_counted(e: &mut Engine, count: u32, size: u32) -> u32 {
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, key_array_bytes(count, size)],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    block.wrapping_add(4)
}

// ---- The animation key tables' registrations ----

// Typed from 00a2c4c0
/// A one-shot registration of animation function tables (called by the static initializers of
/// every unit that includes its header): the first call (the guard byte `011f3696` clear) stores
/// the table entries and answers 1; later calls answer 0.
pub fn register_tcb_rotation_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_3696) != 0 {
        return 0;
    }
    e.mem.set_u32(0x011f_3d5c, 0x0);
    e.mem.set_u32(0x011f_3c3c, 0x0);
    e.mem.set_u32(0x011f_3bac, 0x0);
    e.mem.set_u8(0x011f_3696, 0x1);
    e.mem.set_u32(0x011f_3dec, 0xa2c420);
    e.mem.set_u32(0x011f_3a8c, 0xa2c490);
    e.mem.set_u32(0x011f_39fc, 0xa2bbf0);
    e.mem.set_u32(0x011f_396c, 0xa2be60);
    e.mem.set_u32(0x011f_38dc, 0xa2a600);
    e.mem.set_u8(0x011f_3767, 0x40);
    e.mem.set_u32(0x011f_3ccc, 0xa2bc60);
    e.mem.set_u32(0x011f_3b1c, 0xa2bde0);
    e.mem.set_u32(0x011f_37bc, 0xa2c130);
    e.mem.set_u32(0x011f_384c, 0xa2c1b0);
    1
}

// Typed from 00a2cb80
/// A one-shot registration of animation function tables: the first call (the guard byte
/// `011f3697` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_tcb_float_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_3697) != 0 {
        return 0;
    }
    e.mem.set_u32(0x011f_3d2c, 0x0);
    e.mem.set_u32(0x011f_3c0c, 0x0);
    e.mem.set_u32(0x011f_3b7c, 0x0);
    e.mem.set_u8(0x011f_3697, 0x1);
    e.mem.set_u32(0x011f_3dbc, 0xa2caf0);
    e.mem.set_u32(0x011f_3a5c, 0xa2cb50);
    e.mem.set_u32(0x011f_39cc, 0xa2c5d0);
    e.mem.set_u32(0x011f_393c, 0xa2c660);
    e.mem.set_u32(0x011f_38ac, 0xa2a600);
    e.mem.set_u8(0x011f_375b, 0x1c);
    e.mem.set_u32(0x011f_3c9c, 0xa2c610);
    e.mem.set_u32(0x011f_3aec, 0xa2c550);
    e.mem.set_u32(0x011f_378c, 0xa2c7a0);
    e.mem.set_u32(0x011f_381c, 0xa2c890);
    1
}

// Typed from 00a2ce20
/// A one-shot registration of animation function tables: the first call (the guard byte
/// `011f3698` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_small_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_3698) != 0 {
        return 0;
    }
    e.mem.set_u32(0x011f_3dac, 0x0);
    e.mem.set_u32(0x011f_3c8c, 0x0);
    e.mem.set_u32(0x011f_3bfc, 0x0);
    e.mem.set_u8(0x011f_3698, 0x1);
    e.mem.set_u32(0x011f_3e3c, 0xa2cdc0);
    e.mem.set_u32(0x011f_3adc, 0xa2cc60);
    e.mem.set_u32(0x011f_3a4c, 0xa2cc10);
    e.mem.set_u32(0x011f_39bc, 0xa2cc90);
    e.mem.set_u32(0x011f_392c, 0xa2a600);
    e.mem.set_u8(0x011f_377b, 0x8);
    e.mem.set_u32(0x011f_3d1c, 0xa2cc40);
    e.mem.set_u32(0x011f_3b6c, 0xa2cc30);
    e.mem.set_u32(0x011f_380c, 0xa29680);
    e.mem.set_u32(0x011f_389c, 0xa2ccd0);
    1
}

// Typed from 00a2d140
/// A one-shot registration of animation function tables: the first call (the guard byte
/// `011f3699` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_colour_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_3699) != 0 {
        return 0;
    }
    e.mem.set_u32(0x011f_3d7c, 0x0);
    e.mem.set_u32(0x011f_3c5c, 0x0);
    e.mem.set_u32(0x011f_3bcc, 0x0);
    e.mem.set_u32(0x011f_37dc, 0x0);
    e.mem.set_u8(0x011f_3699, 0x1);
    e.mem.set_u32(0x011f_3e0c, 0xa2cf60);
    e.mem.set_u32(0x011f_3aac, 0xa2cfd0);
    e.mem.set_u32(0x011f_3a1c, 0xa2ab10);
    e.mem.set_u32(0x011f_398c, 0xa2ced0);
    e.mem.set_u32(0x011f_38fc, 0xa2a600);
    e.mem.set_u8(0x011f_376f, 0x14);
    e.mem.set_u32(0x011f_3cec, 0xa2cf20);
    e.mem.set_u32(0x011f_3b3c, 0xa2a1a0);
    e.mem.set_u32(0x011f_386c, 0xa2d000);
    1
}

// Typed from 00a2d360
/// A one-shot registration of animation function tables: the first call (the guard byte
/// `011f369a` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_float_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_369a) != 0 {
        return 0;
    }
    e.mem.set_u32(0x011f_3d34, 0x0);
    e.mem.set_u32(0x011f_3c14, 0x0);
    e.mem.set_u32(0x011f_3b84, 0x0);
    e.mem.set_u8(0x011f_369a, 0x1);
    e.mem.set_u32(0x011f_3dc4, 0xa2a5a0);
    e.mem.set_u32(0x011f_3a64, 0xa2d230);
    e.mem.set_u32(0x011f_39d4, 0xa2d1e0);
    e.mem.set_u32(0x011f_3944, 0xa2cc90);
    e.mem.set_u32(0x011f_38b4, 0xa2a600);
    e.mem.set_u8(0x011f_375d, 0x8);
    e.mem.set_u32(0x011f_3ca4, 0xa2d200);
    e.mem.set_u32(0x011f_3af4, 0xa2d1d0);
    e.mem.set_u32(0x011f_3794, 0xa29680);
    e.mem.set_u32(0x011f_3824, 0xa2d260);
    1
}

// Typed from 00a2d610
/// A one-shot registration of animation function tables: the first call (the guard byte
/// `011f369b` clear) stores the table entries, stores the 0x10-byte key size and the two
/// (row, column) entries of `00a2d5b0`, and answers 1; later calls answer 0.
pub fn register_position_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_369b) != 0 {
        return 0;
    }
    e.mem.set_u8(0x011f_369b, 0x1);
    e.mem.set_u32(0x011f_3ddc, 0xa2a8e0);
    e.mem.set_u32(0x011f_3a7c, 0xa2d470);
    e.mem.set_u32(0x011f_39ec, 0xa2a7b0);
    e.mem.set_u32(0x011f_395c, 0xa27040);
    e.mem.set_u32(0x011f_38cc, 0xa2a600);
    e.mem.set_u8(0x011f_3763, 0x10);
    typed_call!(FAMILY, 0x00a2_d5b0, table_entry(e, 1, 5));
    1
}

// Typed from 00a2d810
/// A one-shot registration of animation function tables: the first call (the guard byte
/// `011f369c` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_rotation_key_tables(e: &mut Engine) -> u32 {
    if e.mem.u8(0x011f_369c) != 0 {
        return 0;
    }
    e.mem.set_u32(0x011f_3d64, 0x0);
    e.mem.set_u32(0x011f_3c44, 0x0);
    e.mem.set_u32(0x011f_3bb4, 0x0);
    e.mem.set_u8(0x011f_369c, 0x1);
    e.mem.set_u32(0x011f_3df4, 0xa2abc0);
    e.mem.set_u32(0x011f_3a94, 0xa2d690);
    e.mem.set_u32(0x011f_3a04, 0xa2ab10);
    e.mem.set_u32(0x011f_3974, 0xa2ab40);
    e.mem.set_u32(0x011f_38e4, 0xa2a600);
    e.mem.set_u8(0x011f_3769, 0x14);
    e.mem.set_u32(0x011f_3cd4, 0xa2cf20);
    e.mem.set_u32(0x011f_3b24, 0xa2d680);
    e.mem.set_u32(0x011f_37c4, 0xa2d670);
    e.mem.set_u32(0x011f_3854, 0xa2d6c0);
    1
}

// Typed from 00a2d5b0
/// Stores animation function-table entries for one (row, column) pair: the offset is
/// `(row * 6 + column) * 4` into each table.
pub fn table_entry(e: &mut Engine, row: u32, column: u32) {
    let at = row
        .wrapping_mul(3)
        .wrapping_mul(2)
        .wrapping_add(column)
        .wrapping_mul(4);
    e.mem.set_u32(at.wrapping_add(0x011f_3d20), 0xa291e0);
    e.mem.set_u32(at.wrapping_add(0x011f_3c90), 0xa2d3f0);
    e.mem.set_u32(at.wrapping_add(0x011f_3c00), 0xa2d420);
    e.mem.set_u32(at.wrapping_add(0x011f_3b70), 0xa27470);
    e.mem.set_u32(at.wrapping_add(0x011f_3ae0), 0xa2a7e0);
    e.mem.set_u32(at.wrapping_add(0x011f_3780), 0xa29680);
    e.mem.set_u32(at.wrapping_add(0x011f_3810), 0xa2d4a0);
}

// ---- The TCB rotation keys ----

// Typed from 00a2bdb0
/// The element constructor of the 0x40-byte rotation keys (`thiscall`, no stack words): sets the
/// quaternion at +4 to (0, 0, 0, 0) (`00a6db50`) and answers `this`.
pub fn tcb_rot_key_construct(e: &mut Engine, this: u32) -> u32 {
    e.call(
        QUATERNION_SET,
        &args![this.wrapping_add(4), 0u32, 0u32, 0u32, 0u32],
    );
    this
}

// Typed from 00a2bde0
/// The 0x40-byte TCB rotation keys' equal function (`cdecl`, two keys): the rotation keys'
/// equal function (`00a28a80`; its answer when false), then tension, continuity and bias
/// (+0x14..+0x1c) as floats and the quaternions at +0x20 and +0x30 (`00a92660`). Answers 1 or 0.
pub fn tcb_rot_key_equal(e: &mut Engine, first: u32, second: u32) -> u32 {
    let equal = e.call(ROT_KEYS_EQUAL, &args![first, second]).u32();
    if equal & 0xff == 0 {
        return equal;
    }
    if !floats_equal(e, first, second, &[0x14, 0x18, 0x1c]) {
        return 0;
    }
    for offset in [0x20u32, 0x30] {
        if !e
            .call(
                FOUR_FLOATS_EQUAL,
                &args![first.wrapping_add(offset), second.wrapping_add(offset)],
            )
            .bool()
        {
            return 0;
        }
    }
    1
}

// Typed from 00a2be60
/// The TCB rotation keys' array function (`cdecl`, the count): `count` keys of 0x40 bytes built
/// by `00a2bdb0`.
pub fn tcb_rot_keys_array(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x40, Some(0x00a2_bdb0))
}

// Typed from 00a2c390
/// The TCB rotation key's save function (`cdecl`, (stream, key)): the time and quaternion
/// (`00a28720`), then the 4-byte tension (+0x14), continuity (+0x18) and bias (+0x1c).
pub fn tcb_rot_key_save(e: &mut Engine, stream: u32, key: u32) {
    e.call(ROT_KEY_SAVE, &args![stream, key]);
    write_words(e, stream, key, [0x14, 0x18, 0x1c]);
}

// Typed from 00a2c490
/// The TCB rotation keys' save function (`cdecl`, (stream, keys, count)): the single-key save
/// (`00a2c390`) on each 0x40-byte key.
pub fn tcb_rot_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    let mut key = keys;
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_c390, tcb_rot_key_save(e, stream, key));
        key = key.wrapping_add(0x40);
    }
}

// Typed from 00a2c550
/// The 0x1c-byte TCB float keys' equal function (`cdecl`, two keys): the float keys' equal
/// function (`00a26b00`; its answer when false), then the floats at +8..+0x18 (tension,
/// continuity, bias and the two tangents). Answers 1 or 0.
pub fn tcb_float_key_equal(e: &mut Engine, first: u32, second: u32) -> u32 {
    let equal = e.call(FLOAT_KEYS_EQUAL, &args![first, second]).u32();
    if equal & 0xff == 0 {
        return equal;
    }
    u32::from(floats_equal(
        e,
        first,
        second,
        &[0x8, 0xc, 0x10, 0x14, 0x18],
    ))
}

// Typed from 00a2c5d0
/// The TCB float keys' copy function (`cdecl`, (destination, source)): all seven floats through
/// the x87 stack.
pub fn tcb_float_key_copy(e: &mut Engine, dest: u32, source: u32) {
    copy_key(e, dest, source, 0x1c, &[0, 4, 8, 0xc, 0x10, 0x14, 0x18]);
}

// Typed from 00a2c660
/// The TCB float keys' array function (`cdecl`, the count): `count` keys of 0x1c bytes, not
/// constructed.
pub fn tcb_float_keys_array(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x1c, None)
}

// Typed from 00a2c9d0
/// The float key's load function (`thiscall`, the stream, `RET 4`): the base part
/// (`00a26eb0`), then three 4-byte values into +8, +0xc and +0x10.
pub fn float_key_load(e: &mut Engine, this: u32, stream: u32) {
    e.call(FLOAT_KEY_LOAD_BASE, &args![this, stream]);
    e.with_stack(4, |e, count| {
        for offset in [0x8, 0xc, 0x10] {
            read_word(e, stream, this.wrapping_add(offset), count.addr());
        }
    });
}

// Typed from 00a2c300
/// The rotation key's load function (`thiscall`, the stream, `RET 4`): the base part
/// (`00a29640`), then three 4-byte values into +0x14, +0x18 and +0x1c.
pub fn rot_key_load(e: &mut Engine, this: u32, stream: u32) {
    e.call(ROTATION_KEY_LOAD_BASE, &args![this, stream]);
    e.with_stack(4, |e, count| {
        for offset in [0x14, 0x18, 0x1c] {
            read_word(e, stream, this.wrapping_add(offset), count.addr());
        }
    });
}

// Typed from 00a2c420
/// A function-table entry of `00a2c4c0` (`cdecl`, (stream, count)): a counted array of `count`
/// 0x40-byte rotation keys from the memory manager, built by `00a2bdb0` (the array constructor
/// iterator, when the allocation succeeded), then each loaded from `stream` (`00a2c300`).
/// Answers the first key (0 when the allocation failed).
pub fn rot_keys_create(e: &mut Engine, stream: u32, count: u32) -> u32 {
    let keys = allocate_counted(e, count, 0x40);
    if keys != 0 {
        e.call(
            VECTOR_CONSTRUCT,
            &args![keys, 0x40u32, count, 0x00a2_bdb0u32],
        );
    }
    let mut key = keys;
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_c300, rot_key_load(e, key, stream));
        key = key.wrapping_add(0x40);
    }
    keys
}

// Typed from 00a2caf0
/// A function-table entry of `00a2cb80` (`cdecl`, (stream, count)): a counted array of `count`
/// 0x1c-byte keys, each loaded by `00a2c9d0` (no constructor). Answers the first key (0 when
/// the allocation failed).
pub fn tcb_float_keys_create(e: &mut Engine, stream: u32, count: u32) -> u32 {
    let keys = allocate_counted(e, count, 0x1c);
    let mut key = keys;
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_c9d0, float_key_load(e, key, stream));
        key = key.wrapping_add(0x1c);
    }
    keys
}

// Typed from 00a2cdc0
/// A function-table entry of `00a2ce20` (`cdecl`, (stream, count)): a counted array of `count`
/// 8-byte keys, each loaded by `00a29580`. Answers the first key (0 when the allocation failed).
pub fn small_keys_create(e: &mut Engine, stream: u32, count: u32) -> u32 {
    let keys = allocate_counted(e, count, 0x8);
    let mut key = keys;
    for _ in 0..count {
        e.call(SMALL_KEY_LOAD, &args![key, stream]);
        key = key.wrapping_add(0x8);
    }
    keys
}

// Typed from 00a2ca60
/// The TCB float key's save function (`cdecl`, (stream, key)): the time and value
/// (`00a26ef0`), then the 4-byte tension (+8), continuity (+0xc) and bias (+0x10).
pub fn tcb_float_key_save(e: &mut Engine, stream: u32, key: u32) {
    e.call(FLOAT_KEY_SAVE, &args![stream, key]);
    write_words(e, stream, key, [0x8, 0xc, 0x10]);
}

// Typed from 00a2cb50
/// The TCB float keys' save function (`cdecl`, (stream, keys, count)): the single-key save
/// (`00a2ca60`) on each 0x1c-byte key.
pub fn tcb_float_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    let mut key = keys;
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_ca60, tcb_float_key_save(e, stream, key));
        key = key.wrapping_add(0x1c);
    }
}

// Typed from 00a2cc10
/// The one-byte keys' copy function (`cdecl`, (destination, source)): the time through the x87
/// stack and the byte at +4.
pub fn byte_key_copy(e: &mut Engine, dest: u32, source: u32) {
    let time = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(dest, time);
    let value = e.mem.u8(source.wrapping_add(4));
    e.mem.set_u8(dest.wrapping_add(4), value);
}

// Typed from 00a2cc30
/// A jump to `00a291a0`, the one-byte keys' equal function (`cdecl`, two keys).
pub fn byte_key_equal(e: &mut Engine, first: u32, second: u32) -> u32 {
    e.call(BYTE_KEYS_EQUAL, &args![first, second]).u32()
}

// Typed from 00a2cc60
/// The one-byte keys' save function (`cdecl`, (stream, keys, count)): `00a295f0` on each 8-byte
/// key.
pub fn byte_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    save_keys(e, BYTE_KEY_SAVE, stream, keys, count, 8);
}

// Typed from 00a2cc90
/// The 8-byte keys' array function (`cdecl`, the count): `count` keys, not constructed.
pub fn small_keys_array(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 8, None)
}

// Typed from 00a2ceb0
/// The constructor of the step colour keys' arrays (`thiscall`, no stack words): the four floats
/// at +4 set to 0. Answers `this`.
pub fn colour_key_construct(e: &mut Engine, this: u32) -> u32 {
    let zero = x87_store32(0.0);
    for offset in [4u32, 8, 0xc, 0x10] {
        e.mem.set_u32(this.wrapping_add(offset), zero);
    }
    this
}

// Typed from 00a2ced0
/// The step colour keys' array function (`cdecl`, the count): `count` keys of 0x14 bytes built
/// by `00a2ceb0`.
pub fn colour_keys_array(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x14, Some(0x00a2_ceb0))
}

// Typed from 00a2cf60
/// The step colour keys' create function (`cdecl`, (stream, count)): `count` keys built by
/// `00a2ceb0` and read by `00a29640`. Answers the keys.
pub fn colour_keys_create(e: &mut Engine, stream: u32, count: u32) -> u32 {
    let keys = alloc_keys(e, count, 0x14, Some(0x00a2_ceb0));
    let mut key = keys;
    for _ in 0..count {
        e.call(ROTATION_KEY_LOAD_BASE, &args![key, stream]);
        key = key.wrapping_add(0x14);
    }
    keys
}

// Typed from 00a2cfd0
/// The colour keys' save function (`cdecl`, (stream, keys, count)): `00a29660` on each
/// 0x14-byte key.
pub fn colour_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    save_keys(e, COLOR_KEY_SAVE, stream, keys, count, 0x14);
}

// Typed from 00a2d1d0
/// A jump to `00a26b00`, the float keys' equal function (`cdecl`, two keys).
pub fn float_key_equal(e: &mut Engine, first: u32, second: u32) -> u32 {
    e.call(FLOAT_KEYS_EQUAL, &args![first, second]).u32()
}

// Typed from 00a2d1e0
/// The 8-byte float keys' copy function (`cdecl`, (destination, source)): time and value through
/// the x87 stack.
pub fn float_key_copy(e: &mut Engine, dest: u32, source: u32) {
    copy_key(e, dest, source, 8, &[0, 4]);
}

// Typed from 00a2d230
/// The 8-byte float keys' save function (`cdecl`, (stream, keys, count)): `00a26ef0` on each
/// key.
pub fn float_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    save_keys(e, FLOAT_KEY_SAVE, stream, keys, count, 8);
}

// Typed from 00a2d420
/// `cdecl`, (time (not read), first key, second key, result): `first - second` of the two keys'
/// positions (+4), each stored as a `float`. All three are computed before any is written, so a
/// result overlapping a key reads it as the exe does.
pub fn position_difference(e: &mut Engine, _unused_0: u32, first: u32, second: u32, result: u32) {
    let mut words = [0u32; 3];
    for (i, word) in (0u32..).zip(words.iter_mut()) {
        let at = 4 + 4 * i;
        *word = x87_store32(x87_sub(
            x87_load32(e.mem.u32(first.wrapping_add(at))),
            x87_m32(e.mem.u32(second.wrapping_add(at))),
        ));
    }
    for (i, word) in (0u32..).zip(words.iter()) {
        e.mem.set_u32(result.wrapping_add(4 * i), *word);
    }
}

// Typed from 00a2d470
/// The 16-byte position keys' save function (`cdecl`, (stream, keys, count)): `00a27450` on
/// each key.
pub fn position_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    save_keys(e, POS_KEY_SAVE, stream, keys, count, 0x10);
}

// Typed from 00a2d680
/// A jump to `00a28a80`, the rotation keys' equal function (`cdecl`, two keys).
pub fn rot_key_equal(e: &mut Engine, first: u32, second: u32) -> u32 {
    e.call(ROT_KEYS_EQUAL, &args![first, second]).u32()
}

// Typed from 00a2d690
/// The 20-byte rotation keys' save function (`cdecl`, (stream, keys, count)): `00a28720` on
/// each key.
pub fn rotation_keys_save(e: &mut Engine, stream: u32, keys: u32, count: u32) {
    save_keys(e, ROT_KEY_SAVE, stream, keys, count, 0x14);
}

// Typed from 00a2d670
/// A jump to `00a28ab0` (`cdecl`, three words): the rotation keys' preparation.
pub fn keys_prepare(e: &mut Engine, keys: u32, count: u32, stride: u32) {
    e.call(KEYS_PREPARE, &args![keys, count, stride]);
}

/// The first key while 1.0 is above `time` (`FLD1; FCOMP`, `TEST AH,0x41`), the second otherwise
/// (also for a NaN): the shared choice of `00a2cc40`, `00a2cf20` and `00a2d3f0`.
fn choose_key(time: u32, first: u32, second: u32) -> u32 {
    if 1.0 > x87_m32(time) {
        first
    } else {
        second
    }
}

// Typed from 00a2d3f0
/// A function-table entry `00a2d5b0` stores (`cdecl`, (time, first key, second key, result)): the
/// three words at +4 of the chosen key into `result`.
pub fn step_rotation_keys(e: &mut Engine, time: u32, first: u32, second: u32, result: u32) {
    let key = choose_key(time, first, second);
    for i in 0..3 {
        let word = e.mem.u32(key.wrapping_add(4).wrapping_add(i * 4));
        e.mem.set_u32(result.wrapping_add(i * 4), word);
    }
}

// Typed from 00a2e1b0
/// (`thiscall`, six words, `RET 0x18`; `this` is not read): `00a351d0` on the first word with
/// the other five (the three floats copied through the x87 stack).
#[allow(clippy::too_many_arguments)]
pub fn sequence_morph(
    e: &mut Engine,
    _this: u32,
    source: u32,
    destination: u32,
    duration: u32,
    priority: u32,
    source_weight: u32,
    destination_weight: u32,
) -> u32 {
    e.call(
        SEQUENCE_MORPH,
        &args![
            source,
            destination,
            x87_quiet_bits(duration),
            priority,
            x87_quiet_bits(source_weight),
            x87_quiet_bits(destination_weight)
        ],
    )
    .u32()
}

// ---- The tangents ----

// Typed from 00a2c6a0
/// (`cdecl`, (key, previous value, next value, interval before, interval after), the four floats
/// as words): the two tangents of a 0x1c-byte tension / continuity / bias float key (value +4,
/// tension +8, continuity +0xc, bias +0x10), stored at +0x14 and +0x18. Each x87 instruction is
/// one helper call in the exe's order; the function's own stack words are reused for the
/// intermediate floats exactly as the exe stores and reloads them (kept in locals here, as the
/// translation does).
pub fn float_key_tangents(
    e: &mut Engine,
    key: u32,
    previous: u32,
    next: u32,
    interval_before: u32,
    interval_after: u32,
) {
    let m32 = |e: &Engine, at: u32| x87_m32(e.mem.u32(at));
    let load = |e: &Engine, at: u32| x87_load32(e.mem.u32(at));
    let value = load(e, key.wrapping_add(4));
    // L0 = value - previous; L8 = next - value.
    let before = x87_store32(x87_sub(value, x87_m32(previous)));
    let after = x87_store32(x87_sub(x87_load32(next), m32(e, key.wrapping_add(4))));
    // The bias: 1 + b (in the first argument word) and 1 - b.
    let bias = load(e, key.wrapping_add(0x10));
    let bias_plus = x87_store32(x87_add(bias, 1.0));
    let bias = load(e, key.wrapping_add(0x10));
    let bias_minus = x87_store32(x87_sub(1.0, bias));
    // (1 - tension) * 0.5 (in the second argument word).
    let tension = load(e, key.wrapping_add(0x8));
    let half_tension = x87_store32(x87_mul(x87_sub(1.0, tension), e.mem.f64(HALF_DOUBLE)));
    // 1 + continuity (in the key pointer's slot).
    let continuity = load(e, key.wrapping_add(0xc));
    let continuity_plus = x87_store32(x87_add(continuity, 1.0));
    // (1 + c) * h into the second word; the stack keeps h.
    let h = x87_load32(half_tension);
    let product = x87_store32(x87_mul(x87_load32(continuity_plus), h));
    // (1 - c) into the slot, then h * (1 - c).
    let continuity = load(e, key.wrapping_add(0xc));
    let continuity_minus = x87_store32(x87_sub(1.0, continuity));
    let r = x87_store32(x87_mul(h, x87_m32(continuity_minus)));
    // 2 / (before + after) into the third word; the stack keeps after and before.
    let w3 = x87_load32(interval_before);
    let w4 = x87_load32(interval_after);
    let sum = x87_add(w3, w4);
    let scale = x87_store32(x87_div(e.mem.f64(TWO_DOUBLE), sum));
    // p * q, and X = p * q * after + r * (1 + b) * before (into the second word).
    let p = x87_load32(product);
    let q = x87_load32(bias_minus);
    let pq = x87_mul(p, q);
    let d1 = x87_load32(after);
    let pq_d1 = x87_mul(pq, d1);
    let r_term = x87_mul(x87_mul(x87_load32(r), x87_m32(bias_plus)), x87_m32(before));
    let x = x87_add(pq_d1, r_term);
    let x_word = x87_store32(x);
    // The first tangent: interval before * scale * X.
    let x = x87_load32(x_word);
    let m = x87_load32(scale);
    let first = x87_mul(x87_mul(w3, m), x);
    e.mem.set_u32(key.wrapping_add(0x14), x87_store32(first));
    // Z = p * (1 + b) * before + q * r * after, then interval after * scale * Z.
    let qr = x87_mul(q, x87_m32(r));
    let d1_qr = x87_mul(d1, qr);
    let pa = x87_mul(p, x87_load32(bias_plus));
    let pa_d0 = x87_mul(pa, x87_load32(before));
    let z = x87_store32(x87_add(pa_d0, d1_qr));
    let w4_m = x87_mul(w4, m);
    let second = x87_mul(x87_load32(z), w4_m);
    e.mem.set_u32(key.wrapping_add(0x18), x87_store32(second));
}

// Typed from 00a2c7a0
/// A function-table entry of `00a2cb80` (`cdecl`, (keys, count)): with at least two 0x1c-byte
/// keys, the tangents (`00a2c6a0`) of each: the first with (2 * v0 - v1, v1, 1.0, 1.0), the inner
/// ones with their neighbours' values and the time intervals to them, the last with (v[n-2],
/// 2 * v[n-1] - v[n-2], 1.0, 1.0). The mirrored values are rounded to floats (`FSTP` into a
/// stack word) before they are passed.
pub fn tcb_float_keys_fill(e: &mut Engine, keys: u32, count: u32) {
    if count < 2 {
        return;
    }
    let value = |e: &Engine, key: u32| e.mem.u32(key.wrapping_add(4));
    let one = 1.0f32.to_bits();
    let mirrored = x87_store32(x87_sub(
        x87_add(x87_load32(value(e, keys)), x87_load32(value(e, keys))),
        x87_m32(value(e, keys.wrapping_add(0x1c))),
    ));
    let next = x87_quiet_bits(value(e, keys.wrapping_add(0x1c)));
    typed_call!(
        FAMILY,
        0x00a2_c6a0,
        float_key_tangents(e, keys, x87_quiet_bits(mirrored), next, one, one)
    );
    let last_index = count - 1;
    let mut previous = keys;
    for _ in 1..last_index {
        let key = previous.wrapping_add(0x1c);
        let after = x87_store32(x87_sub(
            x87_load32(e.mem.u32(previous.wrapping_add(0x38))),
            x87_m32(e.mem.u32(key)),
        ));
        let before = x87_store32(x87_sub(
            x87_load32(e.mem.u32(key)),
            x87_m32(e.mem.u32(previous)),
        ));
        let next = x87_quiet_bits(e.mem.u32(previous.wrapping_add(0x3c)));
        let prior = x87_quiet_bits(e.mem.u32(previous.wrapping_add(4)));
        typed_call!(
            FAMILY,
            0x00a2_c6a0,
            float_key_tangents(
                e,
                key,
                prior,
                next,
                x87_quiet_bits(before),
                x87_quiet_bits(after)
            )
        );
        previous = key;
    }
    let last = keys.wrapping_add(last_index.wrapping_mul(0x1c));
    let before_last = keys
        .wrapping_add((count - 2).wrapping_mul(0x1c))
        .wrapping_add(4);
    let mirrored = x87_store32(x87_sub(
        x87_add(x87_load32(value(e, last)), x87_load32(value(e, last))),
        x87_m32(e.mem.u32(before_last)),
    ));
    let prior = x87_quiet_bits(e.mem.u32(before_last));
    typed_call!(
        FAMILY,
        0x00a2_c6a0,
        float_key_tangents(e, last, prior, x87_quiet_bits(mirrored), one, one)
    );
}

// Typed from 00a2beb0
/// (`thiscall` on a 0x40-byte rotation key, (previous key, next key), `RET 8`): the key's two
/// derived quaternions from its neighbours: the logarithms of `inverse(previous) * q` and
/// `inverse(q) * next`, weighted by the time ratios and the tension (+0x14), continuity (+0x18)
/// and bias (+0x1c) factors, combined (sum, difference, halved), exponentiated and multiplied
/// onto `q`; the results go to +0x20 and +0x30. The stack frame's buffers are the exe's, and the
/// factors are stored to and reloaded from their float slots in the exe's order.
pub fn tcb_rot_key_derive(e: &mut Engine, this: u32, previous: u32, next: u32) {
    e.with_stack(0xb0, |e, frame| {
        let s = frame.addr();
        let quaternion = this.wrapping_add(4);
        let m32 = |e: &Engine, at: u32| x87_m32(e.mem.u32(at));
        let load = |e: &Engine, at: u32| x87_load32(e.mem.u32(at));
        let store = |e: &mut Engine, at: u32, value: f64| e.mem.set_u32(at, x87_store32(value));

        // The two logarithms (into s+0x5c and s+0x4c).
        let inverse = e
            .call(
                QUATERNION_UNIT_INVERSE,
                &args![s.wrapping_add(0x3c), previous.wrapping_add(4)],
            )
            .u32();
        let product = e
            .call(
                QUATERNION_PRODUCT,
                &args![inverse, s.wrapping_add(0x2c), quaternion],
            )
            .u32();
        e.call(QUATERNION_LOG, &args![s.wrapping_add(0x5c), product]);
        let inverse = e
            .call(
                QUATERNION_UNIT_INVERSE,
                &args![s.wrapping_add(0x2c), quaternion],
            )
            .u32();
        let product = e
            .call(
                QUATERNION_PRODUCT,
                &args![inverse, s.wrapping_add(0x3c), next.wrapping_add(4)],
            )
            .u32();
        e.call(QUATERNION_LOG, &args![s.wrapping_add(0x4c), product]);

        // The factors.
        let span = x87_sub(load(e, next), m32(e, previous));
        store(e, s.wrapping_add(0x28), x87_div(1.0, span));
        let tension = load(e, this.wrapping_add(0x14));
        store(e, s.wrapping_add(0x24), x87_sub(1.0, tension));
        let continuity = load(e, this.wrapping_add(0x18));
        store(e, s.wrapping_add(0x1c), x87_sub(1.0, continuity));
        let continuity = load(e, this.wrapping_add(0x18));
        store(e, s.wrapping_add(0x20), x87_add(continuity, 1.0));
        let bias = load(e, this.wrapping_add(0x1c));
        store(e, s.wrapping_add(0x14), x87_sub(1.0, bias));
        store(
            e,
            s.wrapping_add(0x18),
            x87_add(1.0, m32(e, this.wrapping_add(0x1c))),
        );

        // The first derived quaternion.
        let before = x87_sub(load(e, this), m32(e, previous));
        store(
            e,
            s.wrapping_add(0x10),
            x87_mul(before, m32(e, s.wrapping_add(0x28))),
        );
        let g = x87_mul(load(e, s.wrapping_add(0x10)), m32(e, s.wrapping_add(0x24)));
        e.mem.set_f64(s.wrapping_add(0x2c), g);
        let weight = x87_mul(
            x87_mul(g, m32(e, s.wrapping_add(0x20))),
            m32(e, s.wrapping_add(0x18)),
        );
        store(e, s.wrapping_add(0x10), weight);
        let weight = x87_quiet_bits(e.mem.u32(s.wrapping_add(0x10)));
        let first = e
            .call(
                QUATERNION_SCALE,
                &args![s.wrapping_add(0x3c), weight, s.wrapping_add(0x5c)],
            )
            .u32();
        let other = x87_mul(
            load(e, s.wrapping_add(0x1c)),
            e.mem.f64(s.wrapping_add(0x2c)),
        );
        store(
            e,
            s.wrapping_add(0x10),
            x87_mul(other, m32(e, s.wrapping_add(0x14))),
        );
        let weight = x87_quiet_bits(e.mem.u32(s.wrapping_add(0x10)));
        let second = e
            .call(
                QUATERNION_SCALE,
                &args![s.wrapping_add(0x6c), weight, s.wrapping_add(0x4c)],
            )
            .u32();
        e.call(QUATERNION_SUM, &args![second, s.wrapping_add(0x9c), first]);
        let difference = e
            .call(
                QUATERNION_DIFFERENCE,
                &args![
                    s.wrapping_add(0x9c),
                    s.wrapping_add(0x6c),
                    s.wrapping_add(0x4c)
                ],
            )
            .u32();
        let half = x87_quiet_bits(e.mem.u32(HALF_FLOAT));
        let halved = e
            .call(
                QUATERNION_SCALE,
                &args![s.wrapping_add(0x3c), half, difference],
            )
            .u32();
        let exponential = e
            .call(QUATERNION_EXP, &args![s.wrapping_add(0x2c), halved])
            .u32();
        let result = e
            .call(
                QUATERNION_PRODUCT,
                &args![quaternion, s.wrapping_add(0x7c), exponential],
            )
            .u32();
        for i in 0..4 {
            let word = e.mem.u32(result.wrapping_add(i * 4));
            e.mem
                .set_u32(this.wrapping_add(0x20).wrapping_add(i * 4), word);
        }

        // The second derived quaternion.
        let after = x87_sub(load(e, next), m32(e, this));
        store(
            e,
            s.wrapping_add(0x10),
            x87_mul(after, m32(e, s.wrapping_add(0x28))),
        );
        let g = x87_mul(load(e, s.wrapping_add(0x10)), m32(e, s.wrapping_add(0x24)));
        e.mem.set_f64(s.wrapping_add(0x2c), g);
        let weight = x87_mul(
            x87_mul(g, m32(e, s.wrapping_add(0x1c))),
            m32(e, s.wrapping_add(0x18)),
        );
        store(e, s.wrapping_add(0x18), weight);
        let weight = x87_quiet_bits(e.mem.u32(s.wrapping_add(0x18)));
        let first = e
            .call(
                QUATERNION_SCALE,
                &args![s.wrapping_add(0x7c), weight, s.wrapping_add(0x5c)],
            )
            .u32();
        let other = x87_mul(
            load(e, s.wrapping_add(0x20)),
            e.mem.f64(s.wrapping_add(0x2c)),
        );
        store(
            e,
            s.wrapping_add(0x14),
            x87_mul(other, m32(e, s.wrapping_add(0x14))),
        );
        let weight = x87_quiet_bits(e.mem.u32(s.wrapping_add(0x14)));
        let second = e
            .call(
                QUATERNION_SCALE,
                &args![s.wrapping_add(0x6c), weight, s.wrapping_add(0x4c)],
            )
            .u32();
        e.call(QUATERNION_SUM, &args![second, s.wrapping_add(0x8c), first]);
        let difference = e
            .call(
                QUATERNION_DIFFERENCE,
                &args![
                    s.wrapping_add(0x5c),
                    s.wrapping_add(0x7c),
                    s.wrapping_add(0x8c)
                ],
            )
            .u32();
        let half = x87_quiet_bits(e.mem.u32(HALF_FLOAT));
        let halved = e
            .call(
                QUATERNION_SCALE,
                &args![s.wrapping_add(0x6c), half, difference],
            )
            .u32();
        let exponential = e
            .call(QUATERNION_EXP, &args![s.wrapping_add(0x3c), halved])
            .u32();
        let result = e
            .call(
                QUATERNION_PRODUCT,
                &args![quaternion, s.wrapping_add(0x2c), exponential],
            )
            .u32();
        for i in 0..4 {
            let word = e.mem.u32(result.wrapping_add(i * 4));
            e.mem
                .set_u32(this.wrapping_add(0x30).wrapping_add(i * 4), word);
        }
    });
}

// Typed from 00a2c130
/// A function-table entry of `00a2c4c0` (`cdecl`, (keys, count, stride)): with at least two
/// 0x40-byte rotation keys, `00a28ab0(keys, count, stride)`, then the derived quaternions of each
/// key (`00a2beb0`): the first with itself and the second, each inner one with its neighbours,
/// the last with the one before and itself.
pub fn tcb_rot_keys_fill(e: &mut Engine, keys: u32, count: u32, stride: u32) {
    if count < 2 {
        return;
    }
    e.call(KEYS_PREPARE, &args![keys, count, stride]);
    typed_call!(
        FAMILY,
        0x00a2_beb0,
        tcb_rot_key_derive(e, keys, keys, keys.wrapping_add(0x40))
    );
    let last_index = count - 1;
    if last_index > 1 {
        let mut previous = keys;
        for _ in 0..last_index - 1 {
            let key = previous.wrapping_add(0x40);
            typed_call!(
                FAMILY,
                0x00a2_beb0,
                tcb_rot_key_derive(e, key, previous, previous.wrapping_add(0x80))
            );
            previous = key;
        }
    }
    let last = (last_index << 6).wrapping_add(keys);
    let before_last = ((count - 2) << 6).wrapping_add(keys);
    typed_call!(
        FAMILY,
        0x00a2_beb0,
        tcb_rot_key_derive(e, last, before_last, last)
    );
}

// ---- The insert functions ----

// Typed from 00a2c1b0
/// The TCB rotation keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert
/// body (keys built by `00a2bdb0`), the new key's quaternion from `00a289b0` on the old keys with
/// type 3 and its tension, continuity and bias 0; after an insert the keys are filled again
/// (`00a2c130`).
pub fn tcb_rot_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    if !insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x40,
        Some(0x00a2_bdb0),
        28,
        &mut |e, time, old, count, value| {
            e.call(
                ROT_KEY_VALUE,
                &args![value, time, old, 3u32, count, 0x40u32],
            );
            let zero = x87_store32(0.0);
            for word in 4..7 {
                e.mem.set_u32(value.wrapping_add(4 * word), zero);
            }
        },
    ) {
        return false;
    }
    let keys = e.mem.u32(keys_at);
    let count = e.mem.u32(count_at);
    typed_call!(FAMILY, 0x00a2_c130, tcb_rot_keys_fill(e, keys, count, 0x40));
    true
}

// Typed from 00a2c890
/// The TCB float keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert body
/// (no constructor), the new key's value from `00a26d70` on the old keys with type 3, stored as
/// a `float`, and its tension, continuity and bias 0 (the tangents are left as allocated); after
/// an insert the keys are filled again (`00a2c7a0`).
pub fn tcb_float_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    if !insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x1c,
        None,
        16,
        &mut |e, time, old, count, value| {
            let v = e
                .call(FLOAT_KEY_VALUE, &args![time, old, 3u32, count, 0x1cu32])
                .f64();
            e.mem.set_u32(value, x87_store32(v));
            let zero = x87_store32(0.0);
            for word in 1..4 {
                e.mem.set_u32(value.wrapping_add(4 * word), zero);
            }
        },
    ) {
        return false;
    }
    let keys = e.mem.u32(keys_at);
    let count = e.mem.u32(count_at);
    typed_call!(FAMILY, 0x00a2_c7a0, tcb_float_keys_fill(e, keys, count));
    true
}

// Typed from 00a2ccd0
/// The one-byte keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert body
/// (no constructor), the new key's byte (+4) from `00a29470` on the old keys with type 5.
pub fn byte_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        8,
        None,
        1,
        &mut |e, time, old, count, value| {
            let byte = e
                .call(BYTE_KEY_VALUE, &args![time, old, 5u32, count, 8u32])
                .u8();
            e.mem.set_u8(value, byte);
        },
    )
}

// Typed from 00a2d000
/// The step colour keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert
/// body (keys built by `00a2ceb0`), the new key's colour from `00a298f0` on the old keys with
/// type 5.
pub fn colour_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x14,
        Some(0x00a2_ceb0),
        16,
        &mut |e, time, old, count, value| {
            e.call(
                COLOR_KEY_VALUE,
                &args![value, time, old, 5u32, count, 0x14u32],
            );
        },
    )
}

// Typed from 00a2d260
/// The step float keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert body
/// (no constructor), the new key's value from `00a26d70` on the old keys with type 5, stored as
/// a `float`.
pub fn float_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        8,
        None,
        4,
        &mut |e, time, old, count, value| {
            let v = e
                .call(FLOAT_KEY_VALUE, &args![time, old, 5u32, count, 8u32])
                .f64();
            e.mem.set_u32(value, x87_store32(v));
        },
    )
}

// Typed from 00a2d4a0
/// The step position keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert
/// body (no constructor), the new key's position from `00a276a0` on the old keys with type 5.
pub fn position_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x10,
        None,
        12,
        &mut |e, time, old, count, value| {
            e.call(
                POS_KEY_VALUE,
                &args![value, time, old, 5u32, count, 0x10u32],
            );
        },
    )
}

// Typed from 00a2d6c0
/// The step rotation keys' insert function (`cdecl`, (time, &keys, &count)): the shared insert
/// body (keys built by `00a2bdb0`), the new key's quaternion from `00a289b0` on the old keys
/// with type 5; after an insert `00a28ab0` runs on the new keys and count.
pub fn rot_key_insert(e: &mut Engine, time: f32, keys_at: u32, count_at: u32) -> bool {
    if !insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x14,
        Some(0x00a2_bdb0),
        16,
        &mut |e, time, old, count, value| {
            e.call(
                ROT_KEY_VALUE,
                &args![value, time, old, 5u32, count, 0x14u32],
            );
        },
    ) {
        return false;
    }
    let keys = e.mem.u32(keys_at);
    let count = e.mem.u32(count_at);
    e.call(KEYS_PREPARE, &args![keys, count, 0x14u32]);
    true
}

// ---- The animation unit's start-up and exit ----

// Typed from 00a2d8a0
/// The start-up function `00a2e180` registers (no arguments): once only (byte `011f369d`),
/// registers the 71 class names of [`ANIMATION_LOADERS`] with their creation functions through
/// `00a64900`, registers the post-processing function `00a42c80` through `00a64920`, and ends
/// with a jump to `00a421c0`.
pub fn animation_loaders_register(e: &mut Engine) {
    if e.mem.u8(LOADERS_REGISTERED) != 0 {
        return;
    }
    e.mem.set_u8(LOADERS_REGISTERED, 1);
    for (name, creator) in ANIMATION_LOADERS {
        e.call(REGISTER_LOADER, &args![name, creator]);
    }
    e.call(REGISTER_POST_PROCESS, &args![0x00a4_2c80u32]);
    e.call(LOADER_NEXT_STEP, &args![]);
}

// Typed from 00a2de70
/// The exit function `00a2e180` registers (no arguments): undoes `00a2d8a0` once (byte
/// `011f369d` set): clears the byte, hands each of the 71 class names of
/// [`ANIMATION_LOADERS`] (the same order) to `00a63520`, the post-process function `00a42c80`
/// to `00a63540`, runs `00a2de40` and `00a42230`, and ends with a jump to `00a56df0`.
pub fn animation_loaders_unregister(e: &mut Engine) {
    if e.mem.u8(LOADERS_REGISTERED) == 0 {
        return;
    }
    e.mem.set_u8(LOADERS_REGISTERED, 0);
    for (name, _) in ANIMATION_LOADERS {
        e.call(UNREGISTER_LOADER, &args![name]);
    }
    e.call(UNREGISTER_POST_PROCESS, &args![0x00a4_2c80u32]);
    typed_call!(FAMILY, 0x00a2_de40, animation_list_destroy(e));
    e.call(LOADER_EXIT_STEP, &args![]);
    e.call(LOADER_EXIT_FINAL, &args![]);
}

// Typed from 00a2de40
/// No words: destroys every node of the list at `011f3e7c` (`00a2dd70(3)` on each, the next
/// taken first) and clears the head and `011f3e80`.
pub fn animation_list_destroy(e: &mut Engine) {
    let mut node = e.mem.u32(LIST_HEAD);
    while node != 0 {
        let next = e.mem.u32(node);
        typed_call!(FAMILY, 0x00a2_dd70, node_deleting_destructor(e, node, 3));
        node = next;
    }
    e.mem.set_u32(LIST_COUNT, 0);
    e.mem.set_u32(LIST_HEAD, 0);
}

// Typed from 00a2e180
/// The animation unit's start-up hook (`thiscall`, `this` returned unchanged): increments the
/// counter at `011f36a0` and, when it was zero, registers the unit's two functions (`00a2d8a0`
/// and `00a2de70`) with the runtime's registration (`00aa2080`, `cdecl`).
pub fn animation_start_up(e: &mut Engine, this: u32) -> u32 {
    let count = e.mem.u32(START_UP_COUNT);
    e.mem.set_u32(START_UP_COUNT, count.wrapping_add(1));
    if count == 0 {
        e.call(START_UP_REGISTER, &args![0x00a2_d8a0u32, 0x00a2_de70u32]);
    }
    this
}

// Typed from 00a2dd10
/// (`thiscall`, no stack words): releases the reference-counted pointer at +0xc and the
/// `NiFixedString` at +0x10 (see [`release_pointer_and_name`]; the last deleting call is a tail
/// jump).
pub fn node_release(e: &mut Engine, this: u32) {
    release_pointer_and_name(e, this.wrapping_add(0xc));
}

// Typed from 00a2dd70
/// (`thiscall`, the flags byte, `RET 4`): the deleting destructor of the 0x1c-byte nodes
/// `00a2de40` releases. Without flag 2: `00a2dd10` on +8 and, with flag 1, the node given back to
/// the memory manager; answers `this`. With flag 2 (an array, its count in the word before it):
/// each node from the last to the first releases its pointer (+0x14) and name (+0x18) the same
/// way, and with flag 1 the block (from the count word) is given back; answers the block.
pub fn node_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    if flags & 2 == 0 {
        typed_call!(FAMILY, 0x00a2_dd10, node_release(e, this.wrapping_add(8)));
        if flags & 1 != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
        }
        return this;
    }
    let block = this.wrapping_sub(4);
    let count = e.mem.u32(block);
    let mut field = this
        .wrapping_add(count.wrapping_mul(0x1c))
        .wrapping_add(0x14);
    let mut index = count.wrapping_sub(1) as i32;
    while index >= 0 {
        field = field.wrapping_sub(0x1c);
        release_pointer_and_name(e, field);
        index = index.wrapping_sub(1);
    }
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    block
}

/// This unit's typed functions, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x00a2_bdb0, tcb_rot_key_construct(u32) -> u32),
        entry!(0x00a2_bde0, tcb_rot_key_equal(u32, u32) -> u32),
        entry!(0x00a2_be60, tcb_rot_keys_array(u32) -> u32),
        entry!(0x00a2_beb0, tcb_rot_key_derive(u32, u32, u32)),
        entry!(0x00a2_c130, tcb_rot_keys_fill(u32, u32, u32)),
        entry!(0x00a2_c1b0, tcb_rot_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_c300, rot_key_load(u32, u32)),
        entry!(0x00a2_c390, tcb_rot_key_save(u32, u32)),
        entry!(0x00a2_c420, rot_keys_create(u32, u32) -> u32),
        entry!(0x00a2_c490, tcb_rot_keys_save(u32, u32, u32)),
        entry!(0x00a2_c4c0, register_tcb_rotation_key_tables() -> u32),
        entry!(0x00a2_c550, tcb_float_key_equal(u32, u32) -> u32),
        entry!(0x00a2_c5d0, tcb_float_key_copy(u32, u32)),
        entry!(0x00a2_c660, tcb_float_keys_array(u32) -> u32),
        entry!(0x00a2_c6a0, float_key_tangents(u32, u32, u32, u32, u32)),
        entry!(0x00a2_c7a0, tcb_float_keys_fill(u32, u32)),
        entry!(0x00a2_c890, tcb_float_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_c9d0, float_key_load(u32, u32)),
        entry!(0x00a2_ca60, tcb_float_key_save(u32, u32)),
        entry!(0x00a2_caf0, tcb_float_keys_create(u32, u32) -> u32),
        entry!(0x00a2_cb50, tcb_float_keys_save(u32, u32, u32)),
        entry!(0x00a2_cb80, register_tcb_float_key_tables() -> u32),
        entry!(0x00a2_cc10, byte_key_copy(u32, u32)),
        entry!(0x00a2_cc30, byte_key_equal(u32, u32) -> u32),
        entry!(0x00a2_cc60, byte_keys_save(u32, u32, u32)),
        entry!(0x00a2_cc90, small_keys_array(u32) -> u32),
        entry!(0x00a2_ccd0, byte_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_cdc0, small_keys_create(u32, u32) -> u32),
        entry!(0x00a2_ce20, register_small_key_tables() -> u32),
        entry!(0x00a2_ceb0, colour_key_construct(u32) -> u32),
        entry!(0x00a2_ced0, colour_keys_array(u32) -> u32),
        entry!(0x00a2_cf60, colour_keys_create(u32, u32) -> u32),
        entry!(0x00a2_cfd0, colour_keys_save(u32, u32, u32)),
        entry!(0x00a2_d000, colour_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_d140, register_colour_key_tables() -> u32),
        entry!(0x00a2_d1d0, float_key_equal(u32, u32) -> u32),
        entry!(0x00a2_d1e0, float_key_copy(u32, u32)),
        entry!(0x00a2_d230, float_keys_save(u32, u32, u32)),
        entry!(0x00a2_d260, float_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_d360, register_float_key_tables() -> u32),
        entry!(0x00a2_d3f0, step_rotation_keys(u32, u32, u32, u32)),
        entry!(0x00a2_d420, position_difference(u32, u32, u32, u32)),
        entry!(0x00a2_d470, position_keys_save(u32, u32, u32)),
        entry!(0x00a2_d4a0, position_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_d5b0, table_entry(u32, u32)),
        entry!(0x00a2_d610, register_position_key_tables() -> u32),
        entry!(0x00a2_d670, keys_prepare(u32, u32, u32)),
        entry!(0x00a2_d680, rot_key_equal(u32, u32) -> u32),
        entry!(0x00a2_d690, rotation_keys_save(u32, u32, u32)),
        entry!(0x00a2_d6c0, rot_key_insert(f32, u32, u32) -> bool),
        entry!(0x00a2_d810, register_rotation_key_tables() -> u32),
        entry!(0x00a2_d8a0, animation_loaders_register()),
        entry!(0x00a2_dd10, node_release(u32)),
        entry!(0x00a2_dd70, node_deleting_destructor(u32, u32) -> u32),
        entry!(0x00a2_de40, animation_list_destroy()),
        entry!(0x00a2_de70, animation_loaders_unregister()),
        entry!(0x00a2_e180, animation_start_up(u32) -> u32),
        entry!(0x00a2_e1b0, sequence_morph(u32, u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
