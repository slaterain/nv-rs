//! The SpeedTree tree engine: file sections, branch construction and reduction, leaf levels of
//! detail and transient data. Guest vectors use the PC's 0x18-byte layout.
//!
//! The x87 operations round under the running thread's control word and store at the exe's
//! float stores.

use super::branch::{vector_at, vector_len, INVALID_PARAMETER, OPERATOR_DELETE};
use super::{
    branch, checked_vectors, idv_random, indexedgeometry, leaf_reduction, run_00b32410, FAMILY,
};
use crate::{crt, forms};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `00b06180`: reads a `bool` (one byte of the file's byte vector) from the tree file
/// (`thiscall`, `AL`).
/// `std::basic_string<char>::compare` (two string pointers).
const STRING_COMPARE: u32 = 0x00ac_9da0;
/// `std::string::npos` as the exe reads it (`010173f0`).
const STRING_NPOS: u32 = 0x0101_73f0;
const PARSE_THROW_INFO: u32 = 0x0117_0384;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// The pointer to the text the file's header string is compared with (`011ad36c`).
const HEADER_TEXT_POINTER: u32 = 0x011a_d36c;
/// The 32-bit element vector helpers (`run_00b169c0`): the default constructor and the tidy.
const WORD_DEFAULT_CONSTRUCT: u32 = 0x00b1_7db0;
/// `00b33370`: the destructor of a 32-bit element vector (the array element destructor).
const WORD_DESTRUCTOR: u32 = 0x00b3_3370;
/// The shared empty destructor used by `CIdvRandom`.
const RANDOM_DESTRUCT: u32 = 0x00aa_7830;
/// CRT array construction and destruction, and `_time64`.
const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const EH_VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const TIME64: u32 = 0x00ec_adda;

/// The float constants the code loads (addresses in the exe's data): `-1.0f` (`01012054`), `0.0`
/// and `-1.0` as `double` (`01012060`, `0101a6b0`), the `float`
/// `10.0` (`01017b78`), the `double` the leaf lod scale is multiplied by (`01020758`), the
/// `float` seed range ends (`010162c0`, `0108cb00`), the `float` default of the leaf reduction
/// (`0101e2bc`).
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const TEN_FLOAT: u32 = 0x0101_7b78;
const LOD_SCALE_DOUBLE: u32 = 0x0102_0758;
const SEED_LOW_FLOAT: u32 = 0x0101_62c0;
const SEED_HIGH_FLOAT: u32 = 0x0108_cb00;
const DEFAULT_LEAF_REDUCTION: u32 = 0x0101_e2bc;
/// The two wind constants `00b2bc70` multiplies by (`010a5664`, `010a5668`).
const WIND_SCALE_FIRST: u32 = 0x010a_5664;
const WIND_SCALE_SECOND: u32 = 0x010a_5668;

/// The statics the engine sets: `CIdvBranch`'s flag that lets the last level be expanded
/// (`011ad148`, a byte), the weight level marker (`011ad14c`), the pointer to the leaf info
/// (`011f8bf4`), the vector of branch infos the branches read (`011f8c50`) and the seed counter
/// (`011f8bfc`).
const EXPAND_LAST_FLAG: u32 = 0x011a_d148;
const LEVEL_MARKER: u32 = 0x011a_d14c;
const LEAF_INFO_POINTER: u32 = 0x011f_8bf4;
const BRANCH_INFO_LIST: u32 = 0x011f_8c50;
const BRANCH_COUNTER: u32 = 0x011f_8bfc;

/// The texts the parsers throw with.
const MESSAGE_MISSING_BEGIN: u32 = 0x010a_56b8;
const MESSAGE_NOT_SPT: u32 = 0x010a_5698;
const MESSAGE_MALFORMED_SPT: u32 = 0x010a_5678;
const MESSAGE_MALFORMED_TREE_INFO: u32 = 0x010a_56d4;
const MESSAGE_MALFORMED_BRANCH: u32 = 0x010a_54cc;
const MESSAGE_TOO_MANY_LODS: u32 = 0x010a_5710;
const MESSAGE_MALFORMED_LEAF_LOD: u32 = 0x010a_56f8;
const MESSAGE_MALFORMED_ENGINE_LOD: u32 = 0x010a_572c;
const MESSAGE_MALFORMED_TEXTURES: u32 = 0x010a_5748;
const MESSAGE_MALFORMED_FLARE: u32 = 0x010a_5764;

/// Throws the parse exception for the text at `message`: the string, an exception built from it
/// and a `false` flag, `_CxxThrowException`. Does not return.
fn throw_parse_error(e: &mut Engine, message: u32) -> ! {
    e.with_stack(0x1c, |e, text| {
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, text.addr(), message)
        );
        e.with_stack(0x28, |e, exception| {
            typed_call!(
                FAMILY,
                0x00b0_9480,
                super::tree_file::construct_parse_error(
                    e,
                    Ptr::new(OneWord::one_word(exception)),
                    Ptr::new(OneWord::one_word(text)),
                    0u32
                )
            );
            e.call(CXX_THROW_EXCEPTION, &args![exception, PARSE_THROW_INFO]);
        });
    });
    unreachable!("__CxxThrowException does not return (00ec7894)")
}

/// `ParseInt` of the tree file.
fn parse_int(e: &mut Engine, file: Ptr) -> i32 {
    typed_call!(
        FAMILY,
        0x00b3_ed80,
        super::file_access::parse_int(e, file.cast())
    )
}

/// `ParseFloat` of the tree file (the value `ST0` holds, as the next `FSTP dword` stores it).
fn parse_float(e: &mut Engine, file: Ptr) -> f32 {
    f32::from_bits(x87_store32(
        (typed_call!(
            FAMILY,
            0x00b3_ed20,
            super::file_access::parse_float(e, file.cast())
        ) as f64),
    ))
}

/// The low half of the level number passed to a geometry call.
fn low_half(level: u32) -> u16 {
    let [a, b, _, _] = level.to_le_bytes();
    u16::from_le_bytes([a, b])
}

fn first_of(e: &Engine, vector: u32) -> u32 {
    e.mem.u32(vector.wrapping_add(0x0c))
}

fn last_of(e: &Engine, vector: u32) -> u32 {
    e.mem.u32(vector.wrapping_add(0x10))
}

/// The count of 32-bit elements of the vector at `vector`: `(last - first) >> 2` (arithmetic
/// shift), compared unsigned.
fn word_count(e: &Engine, vector: u32) -> u32 {
    vector_len(e, vector, 4)
}

/// The checked element access of a 32-bit element vector: an index not below the count takes the
/// invalid-parameter path. Answers the address of the element.
fn word_slot(e: &mut Engine, vector: u32, index: u32) -> u32 {
    vector_at(e, vector, index, 4)
}

/// The size in bytes the array allocation asks `operator new` for: `count * 0x18 + 4`, all ones
/// when either step overflows 32 bits (`MUL` with `SETO`, then `ADD` with `SETC`).
fn array_bytes(count: u32) -> u32 {
    count.saturating_mul(0x18).saturating_add(4)
}

/// Allocates the array of `count` empty 32-bit element vectors (0x18 bytes each, the count in
/// the word before the first one, constructed with `__ehvec_ctor`) and answers the address of
/// the first one, or zero when the allocation fails.
fn construct_vector_array(e: &mut Engine, count: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, array_bytes(count))
    )
    .addr();
    if block != 0 {
        e.mem.set_u32(block, count);
        e.call(
            EH_VECTOR_CONSTRUCT,
            &args![
                block.wrapping_add(4),
                0x18u32,
                count,
                WORD_DEFAULT_CONSTRUCT,
                WORD_DESTRUCTOR
            ],
        );
        block.wrapping_add(4)
    } else {
        0
    }
}

// Typed from 00b2ae60
/// `CTreeEngine::_scalar_deleting_destructor_` (Xbox PDB): destroys the engine (`00b2ae90`) and,
/// when bit 0 of `flags` is set, frees it. Returns `this`.
pub fn delete_tree_engine(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b2_ae90, destroy_tree_engine(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00b2ae90
/// The destructor of `CTreeEngine`: destroys the leaf info
/// (`00b3ce30`), tidies the billboard leaf vector (`00b17f50`) and frees its proxy, does the same
/// for the branch info vector, tidies the branch texture file name string (`0044a730`), runs the
/// `CIdvRandom` destructor (`00aa7830`) and the `CIdvCamera` base destructor (`00b3f0a0`).
pub fn destroy_tree_engine(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00b3_ce30,
        super::extents::destroy_owner(e, Ptr::new(t + 0x94))
    );
    typed_call!(
        FAMILY,
        0x00b1_7f50,
        super::branch_sort::tidy_words(e, Ptr::new(t + 0x7C))
    );
    let leaves_proxy = e.mem.u32(t + 0x7C);
    e.call(OPERATOR_DELETE, &args![leaves_proxy]);
    typed_call!(
        FAMILY,
        0x00b1_7f50,
        super::branch_sort::tidy_words(e, Ptr::new(t + 0x60))
    );
    let infos_proxy = e.mem.u32(t + 0x60);
    e.call(OPERATOR_DELETE, &args![infos_proxy]);
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, t + 0x24, true, 0u32)
    );
    e.call(RANDOM_DESTRUCT, &args![t + 0x20]);
    typed_call!(
        FAMILY,
        0x00b3_f0a0,
        super::camera::destroy_camera(e, this.cast())
    );
}

// Typed from 00b2af80
/// `CTreeEngine::Compute` (Xbox PDB). Its argument is the leaf LOD step. The executable reloads
/// the size after branch computation before deriving the LOD parameters.
pub fn compute_tree(e: &mut Engine, this: Ptr, lod_step: f32) {
    let t = this.addr();
    let expand = u8::from(e.mem.u8(t + 0xF0) == 0);
    e.mem.set_u8(EXPAND_LAST_FLAG, expand);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let branch = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b1_0dc0,
            branch::construct(e, Ptr::new(block), Ptr::new(0u32))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(t + 0x58, branch);
    if e.mem.u8(t + 0xF0) == 0 {
        let count = e.mem.u32(t + 0xD8);
        let array = construct_vector_array(e, count);
        e.mem.set_u32(t + 0xEC, array);
    }
    let level = e.mem.u32(t + 0x108);
    e.mem.set_u32(LEVEL_MARKER, level);
    typed_call!(
        FAMILY,
        0x00b3_2350,
        branch::clear_ints(e, Ptr::new(BRANCH_INFO_LIST))
    );
    e.mem.set_u32(LEAF_INFO_POINTER, t + 0x94);
    let mut index = 0u32;
    while index < word_count(e, t + 0x60) {
        let slot = word_slot(e, t + 0x60, index);
        let info = e.mem.u32(slot);
        e.with_stack(4, |e, copy| {
            e.mem.set_u32(copy.addr(), info);
            typed_call!(
                FAMILY,
                0x00b1_5390,
                branch::push_int(e, Ptr::new(BRANCH_INFO_LIST), copy)
            );
        });
        index += 1;
    }
    let seed = e.mem.u32(t + 0x48);
    typed_call!(
        FAMILY,
        0x00b3_f160,
        idv_random::cidv_random_reseed(e, Ptr::new(t + 0x20), seed as i32)
    );
    let size_bits = e.mem.u32(t + 0x4C);
    let variance_bits = e.mem.u32(t + 0x50);
    let high = x87_store32(x87_add(x87_load32(size_bits), x87_m32(variance_bits)));
    let low = x87_store32(x87_sub(x87_load32(size_bits), x87_m32(variance_bits)));
    let drawn = draw_uniform(
        e,
        Ptr::new(t + 0x20),
        f32::from_bits(x87_quiet_bits(low)),
        f32::from_bits(x87_quiet_bits(high)),
    );
    let tree_size = x87_store32(drawn);
    let flare_seed = e.mem.u32(t + 0x54);
    typed_call!(crt::FAMILY, 0x00ec_ada6, crt::math::srand(e, flare_seed));
    let size = f64::from(f32::from_bits(e.mem.u32(t + 0x4C)));
    if size > e.global::<f64>(ZERO_DOUBLE) {
        let mut texture = 0u32;
        while texture < vector_len(e, t + 0xA4, 0x54) {
            // The loop condition just checked this unchanged range.
            if texture >= vector_len(e, t + 0xA4, 0x54) {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let element = texture
                .wrapping_mul(0x54)
                .wrapping_add(first_of(e, t + 0xA4));
            let size_bits = e.mem.u32(t + 0x4C);
            let scaled_x = x87_mul_store32(size_bits, e.mem.u32(element + 0x3C));
            e.mem.set_u32(element + 0x48, x87_quiet_bits(scaled_x));
            let scaled_y = x87_mul_store32(e.mem.u32(t + 0x4C), e.mem.u32(element + 0x40));
            e.mem.set_u32(element + 0x4C, x87_quiet_bits(scaled_y));
            texture += 1;
        }
    }
    let seed = e.mem.u32(t + 0x48);
    typed_call!(
        FAMILY,
        0x00b3_f160,
        idv_random::cidv_random_reseed(e, Ptr::new(t + 0x20), seed as i32)
    );
    let geometry = e.mem.u32(t + 0x5C);
    let lod_levels = e.mem.u16(t + 0x78);
    typed_call!(
        FAMILY,
        0x00b2_fb30,
        indexedgeometry::set_num_lod_levels(e, Ptr::new(geometry), lod_levels)
    );
    let geometry = e.mem.u32(t + 0x5C);
    typed_call!(
        FAMILY,
        0x00b3_06d0,
        indexedgeometry::reset_strip_counter(e, Ptr::new(geometry), 0u16)
    );
    let seed = e.mem.u32(t + 0x48);
    e.mem.set_u32(BRANCH_COUNTER, seed);
    e.with_stack(0x24, |e, matrix| {
        e.with_stack(0xC, |e, direction| {
            let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
            for (i, value) in (0u32..).zip(identity) {
                e.mem.set_f32(matrix.addr() + 4 * i, value);
            }
            e.mem.set_f32(direction.addr(), 0.0);
            e.mem.set_f32(direction.addr() + 4, 0.0);
            e.mem.set_f32(direction.addr() + 8, 1.0);
            let minus_one = x87_quiet(e.global::<f32>(MINUS_ONE_FLOAT));
            let seed = e.mem.u32(t + 0x48);
            let geometry = e.mem.u32(t + 0x5C);
            let branch = e.mem.u32(t + 0x58);
            typed_call!(
                FAMILY,
                0x00b1_1050,
                branch::compute(
                    e,
                    Ptr::new(branch),
                    seed as i32,
                    f32::from_bits(x87_quiet_bits(tree_size)),
                    0i32,
                    Ptr::new(t + 4),
                    0.0f32,
                    0.0f32,
                    matrix,
                    direction,
                    Ptr::new(geometry),
                    Ptr::new(t + 0x7C),
                    1.0f32,
                    seed as i32,
                    minus_one
                )
            );
        });
    });
    typed_call!(FAMILY, 0x00b2_c130, reduce_branches(e, this));
    if e.mem.u8(t + 0xF0) == 0 {
        typed_call!(
            FAMILY,
            0x00b2_c890,
            reduce_leaves(e, this, x87_quiet(lod_step))
        );
    }
    let now = e.call(TIME64, &args![0u32]).u32();
    typed_call!(crt::FAMILY, 0x00ec_ada6, crt::math::srand(e, now));
}

// Typed from 00b2b490
/// `std::vector<CBillboardLeaf *>::_vector_deleting_destructor_` (Xbox PDB name; the body is
/// the vector deleting destructor of the 0x18-byte `std::vector` of 32-bit elements): with bit
/// 1 of `flags` set `this` is the first of an array whose count is the word before it, so each
/// element is destroyed (`__ehvec_dtor`, 0x18 bytes each, with `00b33370`) and, with bit 0
/// also set, the block (the array start, 4 bytes before) is freed; the answer is the array
/// start. Without bit 1 the one vector is tidied (`00b17f50`), its proxy freed and, with bit 0,
/// the vector itself. Returns the (adjusted) pointer.
pub fn delete_leaf_lod_vectors(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let v = this.addr();
    if flags & 2 != 0 {
        let count = e.mem.u32(v.wrapping_sub(4));
        e.call(
            EH_VECTOR_DESTRUCT,
            &args![this, 0x18u32, count, WORD_DESTRUCTOR],
        );
        if flags & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![v.wrapping_sub(4)]);
        }
        Ptr::new(v.wrapping_sub(4))
    } else {
        typed_call!(
            FAMILY,
            0x00b1_7f50,
            super::branch_sort::tidy_words(e, this.cast())
        );
        let proxy = e.mem.u32(v);
        e.call(OPERATOR_DELETE, &args![proxy]);
        if flags & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![this]);
        }
        this
    }
}

// Typed from 00b2b550
/// `CTreeEngine::Parse` (Xbox PDB). Requires the tree header and accepts the legacy leaf
/// cluster section after the end marker.
pub fn parse_tree(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let t = this.addr();
    let f = file.addr();
    e.with_stack(0x1c, |e, header| {
        if parse_int(e, file) != 0x3e8 {
            throw_parse_error(e, MESSAGE_MISSING_BEGIN);
        }
        typed_call!(
            FAMILY,
            0x00b3_ee40,
            super::file_access::parse_string(e, file.cast(), Ptr::new(OneWord::one_word(header)))
        );
        let different = e.with_stack(0x1c, |e, expected| {
            let text = e.mem.u32(HEADER_TEXT_POINTER);
            typed_call!(
                forms::FAMILY,
                0x0044_a4c0,
                forms::debug_string::construct_from_text(e, expected.addr(), text)
            );
            let result = e.call(STRING_COMPARE, &args![header, expected]).i32() != 0;
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, expected.addr(), true, 0u32)
            );
            result
        });
        if different {
            throw_parse_error(e, MESSAGE_NOT_SPT);
        }
        let mut tag = parse_int(e, file);
        loop {
            match tag {
                0x3ea => typed_call!(FAMILY, 0x00b2_bde0, parse_tree_info(e, this, file)),
                0x3ec => {
                    typed_call!(
                        FAMILY,
                        0x00b3_d1b0,
                        super::leafinfo::parse(e, Ptr::new(t + 0x94), file.cast())
                    );
                }
                0x3f3 => {
                    typed_call!(
                        FAMILY,
                        0x00b4_08b0,
                        super::wind::parse_info(e, Ptr::new(t + 0x10C), file.cast())
                    );
                }
                _ => throw_parse_error(e, MESSAGE_MALFORMED_SPT),
            }
            tag = parse_int(e, file);
            if tag == 0x3e9 {
                break;
            }
        }
        let size = last_of(e, f + 4).wrapping_sub(first_of(e, f + 4));
        if e.mem.u32(f) < size
            && typed_call!(
                FAMILY,
                0x00b3_efe0,
                super::file_access::peek_int(e, file.cast())
            ) == 0x1b58
        {
            parse_int(e, file);
            typed_call!(FAMILY, 0x00b2_cbc0, parse_leaf_clusters(e, this, file));
        }
        e.with_stack(0x1c, |e, copy| {
            let copy = typed_call!(
                FAMILY,
                0x00b2_b8d0,
                copy_string(e, Ptr::new(copy.addr()), Ptr::new(t + 0x24))
            );
            typed_call!(
                FAMILY,
                0x00b2_b910,
                assign_string(e, Ptr::new(t + 0x24), copy)
            );
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, copy.addr(), true, 0u32)
            );
        });
        typed_call!(
            FAMILY,
            0x00b2_db10,
            assign_leaf_textures(e, Ptr::new(t + 0xA4), Ptr::new(t + 0xA4))
        );
        let override_size = f64::from(f32::from_bits(e.mem.u32(t + 0x18)));
        if override_size > e.global::<f64>(MINUS_ONE_DOUBLE) {
            let size = x87_quiet(e.mem.f32(t + 0x18));
            let variance = x87_quiet(e.mem.f32(t + 0x1C));
            typed_call!(FAMILY, 0x00b2_bd20, set_size(e, this, size, variance));
        }
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, header.addr(), true, 0u32)
        );
    });
    true
}

// Typed from 00b2b8d0
/// Copy-constructs `this` from `other`: initializes the string with `0044a730` (flag 0,
/// size 0), then copies the range from 0 to `npos` with `0044a580`. Returns `this`.
pub fn copy_string(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, this.addr(), false, 0u32)
    );
    let npos = e.mem.u32(STRING_NPOS);
    typed_call!(
        forms::FAMILY,
        0x0044_a580,
        forms::debug_string::assign_range(e, this.addr(), other.addr(), 0u32, npos)
    );
    this
}

// Typed from 00b2b910
/// Assigns all of the string `other` to the string `this` (`0044a580`: from position 0 to
/// `npos`). Returns `this`.
pub fn assign_string(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let npos = e.mem.u32(STRING_NPOS);
    typed_call!(
        forms::FAMILY,
        0x0044_a580,
        forms::debug_string::assign_range(e, this.addr(), other.addr(), 0u32, npos)
    );
    this
}

// Typed from 00b2b940
/// `CTreeEngine::FreeTransientData` (Xbox PDB): when the transient data is intact
/// (`m_bTransientDataIntact`), destroys and frees the root branch (`00b10e90`) and clears the
/// pointer; for each leaf lod level (when the leaf lod array exists) deletes every billboard
/// leaf through its virtual destructor (slot 0 with flag 1), nulls the entries and clears the
/// vector (`00b32350`); then deletes the leaf lod array (`00b2b490` with flags 3) and clears
/// its pointer, destroys and frees every branch info (`00b3f620`), nulls the entries, clears
/// `m_vBranchInfo` and clears the flag.
pub fn free_transient_data(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u8(t + 0x21) == 0 {
        return;
    }
    let branch = e.mem.u32(t + 0x58);
    if branch != 0 {
        typed_call!(FAMILY, 0x00b1_0e90, branch::destruct(e, Ptr::new(branch)));
        e.call(OPERATOR_DELETE, &args![branch]);
    }
    e.mem.set_u32(t + 0x58, 0);
    let mut level = 0i32;
    while level < e.mem.i32(t + 0xD8) {
        if e.mem.u32(t + 0xEC) != 0 {
            let mut leaf_index = 0u32;
            loop {
                let list = (level as u32)
                    .wrapping_mul(0x18)
                    .wrapping_add(e.mem.u32(t + 0xEC));
                if leaf_index >= word_count(e, list) {
                    break;
                }
                let slot = word_slot(e, list, leaf_index);
                let leaf = e.mem.u32(slot);
                if leaf != 0 {
                    e.vcall(leaf, 0, &args![1u32]);
                }
                let list = (level as u32)
                    .wrapping_mul(0x18)
                    .wrapping_add(e.mem.u32(t + 0xEC));
                let slot = word_slot(e, list, leaf_index);
                e.mem.set_u32(slot, 0);
                leaf_index += 1;
            }
            let list = (level as u32)
                .wrapping_mul(0x18)
                .wrapping_add(e.mem.u32(t + 0xEC));
            typed_call!(FAMILY, 0x00b3_2350, branch::clear_ints(e, Ptr::new(list)));
        }
        level += 1;
    }
    let array = e.mem.u32(t + 0xEC);
    if array != 0 {
        typed_call!(
            FAMILY,
            0x00b2_b490,
            delete_leaf_lod_vectors(e, Ptr::new(array), 3)
        );
    }
    e.mem.set_u32(t + 0xEC, 0);
    let mut info_index = 0u32;
    while info_index < word_count(e, t + 0x60) {
        let slot = word_slot(e, t + 0x60, info_index);
        let info = e.mem.u32(slot);
        if info != 0 {
            typed_call!(
                FAMILY,
                0x00b3_f620,
                super::branchinfo::destructor(e, Ptr::new(info))
            );
            e.call(OPERATOR_DELETE, &args![info]);
        }
        let slot = word_slot(e, t + 0x60, info_index);
        e.mem.set_u32(slot, 0);
        info_index += 1;
    }
    typed_call!(
        FAMILY,
        0x00b3_2350,
        branch::clear_ints(e, Ptr::new(t + 0x60))
    );
    e.mem.set_u8(t + 0x21, 0);
}

// Typed from 00b2bc70
/// A wind strength setter of `CTreeEngine`: stores the
/// strength in `m_sWindInfo.m_fStrength` (`+0x124`) and sets the leaf oscillation vector
/// (`+0x118`): `x = -(c1 * strength * leafFactors.x)`, `y = c1 * strength * leafFactors.x` (both
/// from the constant at `010a5668`) and `z = c0 * strength * leafFactors.y` (the constant at
/// `010a5664`); the sign flip is the x87 `FCHS` of the stored product.
pub fn set_wind_strength(e: &mut Engine, this: Ptr, strength: f32) {
    let t = this.addr();
    let strength_bits = strength.to_bits();
    e.mem.set_u32(t + 0x124, x87_quiet_bits(strength_bits));
    let scale = x87_load32(e.mem.u32(WIND_SCALE_FIRST));
    let z = x87_store32(x87_mul(
        x87_mul(scale, x87_m32(strength_bits)),
        x87_m32(e.mem.u32(t + 0x110)),
    ));
    let scale = x87_load32(e.mem.u32(WIND_SCALE_SECOND));
    let y = x87_store32(x87_mul(
        x87_mul(scale, x87_m32(strength_bits)),
        x87_m32(e.mem.u32(t + 0x10C)),
    ));
    e.mem.set_u32(t + 0x118, x87_quiet_bits(y) ^ 0x8000_0000);
    e.mem.set_u32(t + 0x11C, x87_quiet_bits(y));
    e.mem.set_u32(t + 0x120, x87_quiet_bits(z));
}

// Typed from 00b2bcf0
/// The getter matching `CTreeEngine::SetSize`: writes the
/// tree size (`+0x4C`) to `size` and the size variance (`+0x50`) to `variance`, copying the
/// floats through the x87 stack.
pub fn get_size(e: &mut Engine, this: Ptr, size: Ptr, variance: Ptr) {
    let t = this.addr();
    let size_bits = x87_quiet_bits(e.mem.u32(t + 0x4C));
    e.mem.set_u32(size.addr(), size_bits);
    let variance_bits = x87_quiet_bits(e.mem.u32(t + 0x50));
    e.mem.set_u32(variance.addr(), variance_bits);
}

// Typed from 00b2bd20
/// `CTreeEngine::SetSize` (Xbox PDB): stores the tree size (`+0x4C`) and the size variance
/// (`+0x50`), copying the floats through the x87 stack.
pub fn set_size(e: &mut Engine, this: Ptr, size: f32, variance: f32) {
    let t = this.addr();
    e.mem.set_u32(t + 0x4C, x87_quiet_bits(size.to_bits()));
    e.mem.set_u32(t + 0x50, x87_quiet_bits(variance.to_bits()));
}

// Typed from 00b2bdc0
/// The setter of the lod distances of `CTreeEngine`: the first
/// argument becomes the near distance (`+0x44`), the second the far distance (`+0x40`), copied
/// through the x87 stack.
pub fn set_lod_distances(e: &mut Engine, this: Ptr, near: f32, far: f32) {
    let t = this.addr();
    e.mem.set_u32(t + 0x44, x87_quiet_bits(near.to_bits()));
    e.mem.set_u32(t + 0x40, x87_quiet_bits(far.to_bits()));
}

// Typed from 00b2bde0
/// `CTreeEngine::ParseTreeInfo` (Xbox PDB): reads the tree info section tag by tag until
/// `0x3EB`. `2000` (`0x7D0`) the branch texture file name (a string, copied through two
/// temporaries, then reduced with `CIdvFilename::NoPath` `00b09f90` and assigned to
/// `m_strBranchTextureFilename`); `0x3F6` the branch infos (`00b2c790`); `0x7D1` a float into
/// the far distance (`+0x40`); `0x7D2` a skipped `bool`; `0x7D3` a float into the near distance
/// (`+0x44`); `0x7D4` a skipped int; `0x7D5` the seed (`SetSeed`); `0x7D6`, `0x7D7` floats into
/// the size (`+0x4C`) and its variance (`+0x50`); any other tag throws `"malformed general tree
/// information"`.
pub fn parse_tree_info(e: &mut Engine, this: Ptr, file: Ptr) {
    let t = this.addr();
    let mut tag = parse_int(e, file);
    loop {
        if tag > 0x7d0 {
            match (tag - 0x7d1) as u32 {
                0 => {
                    let value = parse_float(e, file);
                    e.mem.set_f32(t + 0x40, value);
                }
                1 => {
                    typed_call!(FAMILY, 0x00b0_6180, super::speedtreert::parse_bool(e, file));
                }
                2 => {
                    let value = parse_float(e, file);
                    e.mem.set_f32(t + 0x44, value);
                }
                3 => {
                    parse_int(e, file);
                }
                4 => {
                    let seed = parse_int(e, file);
                    typed_call!(FAMILY, 0x00b2_c0c0, set_seed(e, this, seed as u32));
                }
                5 => {
                    let value = parse_float(e, file);
                    e.mem.set_f32(t + 0x4C, value);
                }
                6 => {
                    let value = parse_float(e, file);
                    e.mem.set_f32(t + 0x50, value);
                }
                _ => throw_parse_error(e, MESSAGE_MALFORMED_TREE_INFO),
            }
        } else if tag == 0x7d0 {
            e.with_stack(0x1c, |e, parsed| {
                typed_call!(
                    FAMILY,
                    0x00b3_ee40,
                    super::file_access::parse_string(
                        e,
                        file.cast(),
                        Ptr::new(OneWord::one_word(parsed))
                    )
                );
                e.with_stack(0x1c, |e, copy| {
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, copy.addr(), false, 0u32)
                    );
                    let npos = e.mem.u32(STRING_NPOS);
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a580,
                        forms::debug_string::assign_range(
                            e,
                            copy.addr(),
                            parsed.addr(),
                            0u32,
                            npos
                        )
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, parsed.addr(), true, 0u32)
                    );
                    let npos = e.mem.u32(STRING_NPOS);
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a580,
                        forms::debug_string::assign_range(e, t + 0x24, copy.addr(), 0u32, npos)
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, copy.addr(), true, 0u32)
                    );
                });
            });
            e.with_stack(0x1c, |e, trimmed| {
                let trimmed_name = typed_call!(
                    FAMILY,
                    0x00b0_9f90,
                    super::tree_file::filename_no_path(
                        e,
                        Ptr::new(t + 0x24),
                        Ptr::new(OneWord::one_word(trimmed))
                    )
                )
                .addr();
                let npos = e.mem.u32(STRING_NPOS);
                typed_call!(
                    forms::FAMILY,
                    0x0044_a580,
                    forms::debug_string::assign_range(e, t + 0x24, trimmed_name, 0u32, npos)
                );
                typed_call!(
                    forms::FAMILY,
                    0x0044_a730,
                    forms::debug_string::tidy(e, trimmed.addr(), true, 0u32)
                );
            });
        } else if tag == 0x3f6 {
            typed_call!(FAMILY, 0x00b2_c790, parse_branch_infos(e, this, file));
        } else {
            throw_parse_error(e, MESSAGE_MALFORMED_TREE_INFO);
        }
        tag = parse_int(e, file);
        if tag == 0x3eb {
            return;
        }
    }
}

fn draw_uniform(e: &mut Engine, random: Ptr, low: f32, high: f32) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x00b3_f130,
        idv_random::cidv_random_get_uniform(e, random, low, high)
    ))
}

// Typed from 00b2c0c0
/// `CTreeEngine::SetSeed` (Xbox PDB): a seed of 0 draws one (the generator reseeded with -1,
/// then a uniform float between the constants at `010162c0` and `0108cb00`, truncated with
/// `_ftol2`) into `m_nSeed` (`+0x48`); 1 leaves it unchanged; any other value is stored.
pub fn set_seed(e: &mut Engine, this: Ptr, seed: u32) {
    let t = this.addr();
    if seed == 0 {
        typed_call!(
            FAMILY,
            0x00b3_f160,
            idv_random::cidv_random_reseed(e, Ptr::new(t + 0x20), -1)
        );
        let high = x87_quiet(e.global::<f32>(SEED_HIGH_FLOAT));
        let low = x87_quiet(e.global::<f32>(SEED_LOW_FLOAT));
        let drawn = draw_uniform(e, Ptr::new(t + 0x20), low, high);
        let drawn = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, drawn));
        e.mem.set_u32(t + 0x48, crt::low_word(drawn));
    } else if seed != 1 {
        e.mem.set_u32(t + 0x48, seed);
    }
}

// Typed from 00b2c130
/// Builds the branch and leaf levels of detail. Branches marked as large are retained
/// independently of the size threshold.
pub fn reduce_branches(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.with_stack(0x18, |e, branches| {
        e.with_stack(0x18, |e, moved| {
            e.with_stack(8, |e, random| {
                let a = branches.addr();
                let b = moved.addr();
                typed_call!(
                    FAMILY,
                    0x00b1_7db0,
                    super::branch_sort::construct_word_vector(
                        e,
                        Ptr::new(OneWord::one_word(branches))
                    )
                );
                if e.mem.u32(t + 0x58) != 0 {
                    let geometry = e.mem.u32(t + 0x5C);
                    let triangles = (last_of(e, geometry + 0x88)
                        .wrapping_sub(first_of(e, geometry + 0x88))
                        as i32
                        >> 2) as u32
                        / 3;
                    if triangles & 0xffff != 0 {
                        let root = e.mem.u32(t + 0x58);
                        typed_call!(
                            FAMILY,
                            0x00b1_3820,
                            branch::collect_branches(e, Ptr::new(root), branches)
                        );
                    }
                }
                let mut total = 0u32;
                let mut largest = 0u32;
                let mut index = 0u32;
                while index < word_count(e, a) {
                    let slot = word_slot(e, a, index);
                    let branch = e.mem.u32(slot);
                    let volume = x87_quiet_bits(e.mem.u32(branch + 0x30));
                    total = x87_store32(x87_add(x87_load32(total), x87_m32(volume)));
                    if f64::from(f32::from_bits(largest)) < f64::from(f32::from_bits(volume)) {
                        largest = x87_quiet_bits(volume);
                    }
                    index += 1;
                }
                typed_call!(
                    FAMILY,
                    0x00b3_f100,
                    idv_random::cidv_random_constructor(e, random)
                );
                let fuzz_complement = x87_store32(x87_sub(1.0, x87_load32(e.mem.u32(t + 0x104))));
                typed_call!(
                    FAMILY,
                    0x00b1_7db0,
                    super::branch_sort::construct_word_vector(
                        e,
                        Ptr::new(OneWord::one_word(moved))
                    )
                );
                let mut index = 0u32;
                while index < word_count(e, a) {
                    let slot = word_slot(e, a, index);
                    let branch = e.mem.u32(slot);
                    let volume = x87_quiet_bits(e.mem.u32(branch + 0x30));
                    let limit = x87_mul(x87_load32(largest), x87_m32(fuzz_complement));
                    if f64::from(f32::from_bits(volume)) > limit {
                        let slot = word_slot(e, a, index);
                        typed_call!(
                            FAMILY,
                            0x00b1_5390,
                            branch::push_int(e, moved, Ptr::new(slot))
                        );
                        let begin = first_of(e, a);
                        let (proxy, position) = e.with_stack(8, |e, iterator| {
                            typed_call!(
                                FAMILY,
                                0x00b4_2980,
                                super::frondengine::construct_guide_iterator(
                                    e,
                                    Ptr::new(OneWord::one_word(iterator)),
                                    begin,
                                    Ptr::new(OneWord::one_word(branches))
                                )
                            );
                            typed_call!(
                                FAMILY,
                                0x00b2_e330,
                                super::geometry_storage::advance_words(
                                    e,
                                    Ptr::new(OneWord::one_word(iterator)),
                                    index
                                )
                            );
                            (e.mem.u32(iterator.addr()), e.mem.u32(iterator.addr() + 4))
                        });
                        e.with_stack(8, |e, out| {
                            typed_call!(
                                FAMILY,
                                0x00b2_def0,
                                erase_word(e, branches, out, proxy, position)
                            );
                        });
                        index = index.wrapping_sub(1);
                    } else {
                        let fuzziness = x87_quiet(e.mem.f32(t + 0x100));
                        let drawn = draw_uniform(e, random, 0.0, fuzziness);
                        let u = x87_store32(drawn);
                        let w = x87_store32(x87_sub(1.0, x87_load32(u)));
                        let blended = x87_store32(x87_add(
                            x87_mul(x87_load32(w), x87_m32(volume)),
                            x87_mul(x87_load32(u), x87_m32(largest)),
                        ));
                        let blended_value = f64::from(f32::from_bits(blended));
                        let clamped = if 0.0 <= blended_value || blended_value.is_nan() {
                            blended
                        } else {
                            0.0f32.to_bits()
                        };
                        let clamped = x87_quiet_bits(clamped);
                        let slot = word_slot(e, a, index);
                        let branch = e.mem.u32(slot);
                        e.mem.set_u32(branch + 0x34, x87_quiet_bits(clamped));
                    }
                    index = index.wrapping_add(1);
                }
                typed_call!(FAMILY, 0x00b1_38c0, branch::whole_int_range(e, branches));
                typed_call!(FAMILY, 0x00b1_38c0, branch::whole_int_range(e, moved));
                let mut pending = 0u32;
                while pending < word_count(e, b) {
                    let begin = first_of(e, a);
                    let (proxy, position) = e.with_stack(8, |e, iterator| {
                        typed_call!(
                            FAMILY,
                            0x00b4_2980,
                            super::frondengine::construct_guide_iterator(
                                e,
                                Ptr::new(OneWord::one_word(iterator)),
                                begin,
                                Ptr::new(OneWord::one_word(branches))
                            )
                        );
                        (e.mem.u32(iterator.addr()), e.mem.u32(iterator.addr() + 4))
                    });
                    let slot = word_slot(e, b, pending);
                    e.with_stack(8, |e, out| {
                        typed_call!(
                            FAMILY,
                            0x00b1_56b0,
                            super::flare_vectors::insert_word(
                                e,
                                Ptr::new(OneWord::one_word(branches)),
                                Ptr::new(OneWord::one_word(out)),
                                proxy,
                                position,
                                Ptr::new(OneWord::one_word(slot))
                            )
                        );
                    });
                    pending += 1;
                }
                let levels = e.mem.u32(t + 0x78);
                let mut level = 0u32;
                while level < levels {
                    if level == 0 {
                        let geometry = e.mem.u32(t + 0x5C);
                        typed_call!(
                            FAMILY,
                            0x00b3_0c80,
                            super::geometry_access::release_lod_strips(e, Ptr::new(geometry), 0u16)
                        );
                    }
                    let factor = if (levels as i32) < 2 {
                        1.0f32.to_bits()
                    } else {
                        let low = e.mem.u32(t + 0xF8);
                        let ratio = x87_store32(x87_div(
                            f64::from(level),
                            f64::from(levels.wrapping_sub(1) as i32),
                        ));
                        let span = x87_sub(x87_m32(e.mem.u32(t + 0xF4)), x87_load32(low));
                        x87_store32(x87_add(x87_mul(x87_load32(ratio), span), x87_load32(low)))
                    };
                    let share = x87_quiet_bits(factor);
                    let target = x87_store32(x87_mul(x87_load32(share), x87_m32(total)));
                    let mut count = 0i32;
                    let mut accumulated = 0u32;
                    let mut taken = 0u32;
                    while taken < word_count(e, a)
                        && f64::from(f32::from_bits(accumulated))
                            < f64::from(f32::from_bits(target))
                    {
                        let slot = word_slot(e, a, taken);
                        let branch = e.mem.u32(slot);
                        let volume = x87_quiet_bits(e.mem.u32(branch + 0x30));
                        accumulated =
                            x87_store32(x87_add(x87_load32(accumulated), x87_m32(volume)));
                        count += 1;
                        taken += 1;
                    }
                    let geometry = e.mem.u32(t + 0x5C);
                    typed_call!(
                        FAMILY,
                        0x00b3_06d0,
                        indexedgeometry::reset_strip_counter(
                            e,
                            Ptr::new(geometry),
                            low_half(level)
                        )
                    );
                    if level == 0 && count == 0 {
                        let geometry = e.mem.u32(t + 0x5C);
                        typed_call!(
                            FAMILY,
                            0x00b2_fdc0,
                            indexedgeometry::add_strip(e, Ptr::new(geometry), 0u16, 0u32, 0u16)
                        );
                    } else {
                        let mut placed = 0i32;
                        while placed < count {
                            let slot = word_slot(e, a, placed as u32);
                            let branch = e.mem.u32(slot);
                            let geometry = e.mem.u32(t + 0x5C);
                            typed_call!(
                                FAMILY,
                                0x00b1_35a0,
                                branch::build_strips(
                                    e,
                                    Ptr::new(branch),
                                    low_half(level),
                                    Ptr::new(geometry)
                                )
                            );
                            placed += 1;
                        }
                    }
                    level += 1;
                }
                typed_call!(
                    FAMILY,
                    0x00b1_7f50,
                    super::branch_sort::tidy_words(e, Ptr::new(OneWord::one_word(moved)))
                );
                let moved_proxy = e.mem.u32(b);
                e.call(OPERATOR_DELETE, &args![moved_proxy]);
                e.call(RANDOM_DESTRUCT, &args![random]);
                typed_call!(
                    FAMILY,
                    0x00b1_7f50,
                    super::branch_sort::tidy_words(e, Ptr::new(OneWord::one_word(branches)))
                );
                let branches_proxy = e.mem.u32(a);
                e.call(OPERATOR_DELETE, &args![branches_proxy]);
            });
        });
    });
}

// Typed from 00b2c790
/// The branch info section of `CTreeEngine::ParseTreeInfo`:
/// clears `m_vBranchInfo` (`00b32350`), reads a count and that many branch infos
/// (`SIdvBranchInfo::Parse`, appended with `00b15390`), then the end tag `0x3F7` (else
/// `"malformed branch data"` is thrown).
pub fn parse_branch_infos(e: &mut Engine, this: Ptr, file: Ptr) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00b3_2350,
        branch::clear_ints(e, Ptr::new(t + 0x60))
    );
    let count = parse_int(e, file);
    let mut index = 0i32;
    while index < count {
        let info = typed_call!(
            FAMILY,
            0x00b3_f8e0,
            super::branchinfo::parse(e, file.cast())
        )
        .addr();
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), info);
            typed_call!(
                FAMILY,
                0x00b1_5390,
                branch::push_int(e, Ptr::new(t + 0x60), slot)
            );
        });
        index += 1;
    }
    if parse_int(e, file) != 0x3f7 {
        throw_parse_error(e, MESSAGE_MALFORMED_BRANCH);
    }
}

// Typed from 00b2c890
/// Builds the leaf LODs for `CTreeEngine::Compute`. For each texture it multiplies the
/// larger used dimension (`+0x48` or `+0x4C`) by the spacing tolerance (`+0xBC`).
/// The largest result defaults to 10 when no result exceeds the initial -1.
/// When the LOD array exists, copies the billboard leaves into level zero. For each later
/// level, constructs the reducer (`00b40ad0`) with the leaf info, the largest result scaled
/// by `[01020758]`, the reduction percentage (`+0xFC`), and `1 + level * lod_step`, in that
/// order. The reducer consumes a by-value copy of the previous level's vector and the
/// builder assigns its result to the current level.
pub fn reduce_leaves(e: &mut Engine, this: Ptr, lod_step: f32) {
    let t = this.addr();
    let mut largest = x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
    let mut index = 0u32;
    while index < vector_len(e, t + 0xA4, 0x54) {
        // The loop condition just checked this unchanged range.
        if index >= vector_len(e, t + 0xA4, 0x54) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let element = index.wrapping_mul(0x54).wrapping_add(first_of(e, t + 0xA4));
        let width = e.mem.u32(element + 0x48);
        let height = e.mem.u32(element + 0x4C);
        let chosen = if f64::from(f32::from_bits(height)) < f64::from(f32::from_bits(width)) {
            width
        } else {
            height
        };
        let chosen = x87_quiet_bits(chosen);
        let product = x87_mul(x87_load32(chosen), x87_m32(e.mem.u32(t + 0xBC)));
        if f64::from(f32::from_bits(largest)) < product {
            largest = x87_store32(product);
        }
        index += 1;
    }
    if f64::from(f32::from_bits(largest)) == e.global::<f64>(MINUS_ONE_DOUBLE) {
        largest = x87_quiet_bits(e.mem.u32(TEN_FLOAT));
    }
    if e.mem.u32(t + 0xEC) != 0 {
        let lods = e.mem.u32(t + 0xEC);
        typed_call!(
            FAMILY,
            0x00b3_6330,
            run_00b32410::word_vector_assign(e, Ptr::new(lods), Ptr::new(t + 0x7C))
        );
        let mut level = 1i32;
        while level < e.mem.i32(t + 0xD8) {
            let step_bits = lod_step.to_bits();
            let level_scale =
                x87_store32(x87_add(x87_mul(f64::from(level), x87_m32(step_bits)), 1.0));
            let reduction = x87_quiet_bits(e.mem.u32(t + 0xFC));
            let scaled_size = x87_store32(x87_mul(
                x87_load32(largest),
                e.global::<f64>(LOD_SCALE_DOUBLE),
            ));
            // The leaf reducer is 0x28 bytes: 00b40ad0 runs its base constructor and stores the
            // floats and the word at +0x18 to +0x24 (EBP-0x4c in the exe).
            e.with_stack(0x28, |e, reducer| {
                typed_call!(
                    FAMILY,
                    0x00b4_0ad0,
                    leaf_reduction::construct_leaf_reducer(
                        e,
                        reducer,
                        Ptr::new(t + 0x94),
                        f32::from_bits(x87_quiet_bits(scaled_size)),
                        f32::from_bits(reduction),
                        f32::from_bits(x87_quiet_bits(level_scale))
                    )
                );
                e.with_stack(0x18, |e, previous| {
                    let source = ((level - 1) as u32)
                        .wrapping_mul(0x18)
                        .wrapping_add(e.mem.u32(t + 0xEC));
                    typed_call!(
                        FAMILY,
                        0x00b3_55d0,
                        run_00b32410::word_vector_copy_construct(
                            e,
                            previous.cast(),
                            Ptr::new(source)
                        )
                    );
                    e.with_stack(0x18, |e, result| {
                        let words = [
                            e.mem.u32(previous.addr()),
                            e.mem.u32(previous.addr() + 4),
                            e.mem.u32(previous.addr() + 8),
                            e.mem.u32(previous.addr() + 0xC),
                            e.mem.u32(previous.addr() + 0x10),
                            e.mem.u32(previous.addr() + 0x14),
                        ];
                        let produced = typed_call!(
                            FAMILY,
                            0x00b4_0b30,
                            leaf_reduction::compute_leaf_reduction(
                                e,
                                reducer,
                                result,
                                leaf_reduction::LeafVectorWords(words)
                            )
                        );
                        let target = (level as u32)
                            .wrapping_mul(0x18)
                            .wrapping_add(e.mem.u32(t + 0xEC));
                        typed_call!(
                            FAMILY,
                            0x00b3_6330,
                            run_00b32410::word_vector_assign(e, Ptr::new(target), produced.cast())
                        );
                        typed_call!(
                            FAMILY,
                            0x00b1_7f50,
                            super::branch_sort::tidy_words(e, Ptr::new(OneWord::one_word(result)))
                        );
                        let result_proxy = e.mem.u32(result.addr());
                        e.call(OPERATOR_DELETE, &args![result_proxy]);
                    });
                });
                typed_call!(FAMILY, 0x00b2_e1b0, tidy_pair_vector(e, reducer));
                let reducer_proxy = e.mem.u32(reducer.addr());
                e.call(OPERATOR_DELETE, &args![reducer_proxy]);
            });
            level += 1;
        }
    }
}

// Typed from 00b2cb50
/// The destructor of a vector of 8-byte elements: tidies it
/// (`00b2e1b0`) and frees its proxy block.
pub fn destroy_pair_vector(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00b2_e1b0, tidy_pair_vector(e, this));
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b2cbc0
/// `CTreeEngine::ParseLeafCluster` (Xbox PDB): reads the number of leaf lod levels into
/// `m_sLeafInfo.m_nNumLeafLodLevels` (`+0xD8`), deletes the old leaf lod array (`00b2b490`, flags
/// 3) and makes a new one (an array of that many empty vectors). Then tags until `0x1B59`:
/// `0x1B5A` starts a level (more levels than announced throw `"too many leaf lod levels"`),
/// `0x1B5C` is a leaf (`CBillboardLeaf::Parse`, appended to the level's vector) until `0x1B5B`
/// ends the level; anything else throws `"malformed leaf lod data"`. The end sets
/// `m_bParsedLeafLods` (`+0xF0`).
pub fn parse_leaf_clusters(e: &mut Engine, this: Ptr, file: Ptr) {
    let t = this.addr();
    let mut level = 0i32;
    let count = parse_int(e, file);
    e.mem.set_i32(t + 0xD8, count);
    let old = e.mem.u32(t + 0xEC);
    if old != 0 {
        typed_call!(
            FAMILY,
            0x00b2_b490,
            delete_leaf_lod_vectors(e, Ptr::new(old), 3)
        );
    }
    let count = e.mem.u32(t + 0xD8);
    let array = construct_vector_array(e, count);
    e.mem.set_u32(t + 0xEC, array);
    let mut tag = parse_int(e, file);
    loop {
        if tag == 0x1b59 {
            e.mem.set_u8(t + 0xF0, 1);
            return;
        }
        if level >= e.mem.i32(t + 0xD8) {
            throw_parse_error(e, MESSAGE_TOO_MANY_LODS);
        }
        if tag != 0x1b5a {
            throw_parse_error(e, MESSAGE_MALFORMED_LEAF_LOD);
        }
        tag = parse_int(e, file);
        while tag != 0x1b5b {
            if tag != 0x1b5c {
                throw_parse_error(e, MESSAGE_MALFORMED_LEAF_LOD);
            }
            let leaf = typed_call!(
                FAMILY,
                0x00b4_05c0,
                super::billboardleaf::parse(e, file.cast())
            )
            .addr();
            let list = (level as u32)
                .wrapping_mul(0x18)
                .wrapping_add(e.mem.u32(t + 0xEC));
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), leaf);
                typed_call!(
                    FAMILY,
                    0x00b1_5390,
                    branch::push_int(e, Ptr::new(list), slot)
                );
            });
            tag = parse_int(e, file);
        }
        level += 1;
        tag = parse_int(e, file);
    }
}

// Typed from 00b2ceb0
/// `CTreeEngine::ParseLodInfo` (Xbox PDB; the engine map's stack argument is the tree file):
/// reads tags until `0x232E`: `0x232F` `m_nNumBranchLodLevels` (`+0x78`), `0x2330`
/// `m_fMinBranchVolumePercent` (`+0xF4`), `0x2332` `m_fLeafReductionPercentage` (`+0xFC`; a
/// value of zero becomes the default at `0101e2bc`), `0x2333` the leaf lod level count
/// (`+0xD8`), `0x2334` `m_fMaxBranchVolumePercent` (`+0xF8`), `0x2335`
/// `m_fBranchReductionFuzziness` (`+0x100`), `0x2336` `m_fLargeBranchPercent` (`+0x104`); any
/// other tag (`0x2331` included) throws `"malformed engine lod data"`.
pub fn parse_lod_info(e: &mut Engine, this: Ptr, file: Ptr) {
    let t = this.addr();
    let mut tag = parse_int(e, file);
    loop {
        match tag.wrapping_sub(0x232f) as u32 {
            0 => {
                let value = parse_int(e, file);
                e.mem.set_i32(t + 0x78, value);
            }
            1 => {
                let value = parse_float(e, file);
                e.mem.set_f32(t + 0xF4, value);
            }
            3 => {
                let value = parse_float(e, file);
                e.mem.set_f32(t + 0xFC, value);
                if f64::from(e.mem.f32(t + 0xFC)) == e.global::<f64>(ZERO_DOUBLE) {
                    let default = x87_quiet_bits(e.mem.u32(DEFAULT_LEAF_REDUCTION));
                    e.mem.set_u32(t + 0xFC, default);
                }
            }
            4 => {
                let value = parse_int(e, file);
                e.mem.set_i32(t + 0xD8, value);
            }
            5 => {
                let value = parse_float(e, file);
                e.mem.set_f32(t + 0xF8, value);
            }
            6 => {
                let value = parse_float(e, file);
                e.mem.set_f32(t + 0x100, value);
            }
            7 => {
                let value = parse_float(e, file);
                e.mem.set_f32(t + 0x104, value);
            }
            _ => throw_parse_error(e, MESSAGE_MALFORMED_ENGINE_LOD),
        }
        tag = parse_int(e, file);
        if tag == 0x232e {
            return;
        }
    }
}

// Typed from 00b2d090
/// `CTreeEngine::ParseTextureControls` (Xbox PDB; the stack argument is the tree file): for each
/// branch info the tag `0x3A9A`, a `bool` into `m_bRandomTCoordOffset` (`+0x1E`), the tag
/// `0x3A9B` and a float into `m_fTwist` (`+0x20`); then the end tag `0x3A99`. Any other tag
/// throws `"malformed texture controls"`.
pub fn parse_texture_controls(e: &mut Engine, this: Ptr, file: Ptr) {
    let t = this.addr();
    let mut index = 0u32;
    loop {
        if index >= word_count(e, t + 0x60) {
            if parse_int(e, file) != 0x3a99 {
                throw_parse_error(e, MESSAGE_MALFORMED_TEXTURES);
            }
            return;
        }
        if parse_int(e, file) != 0x3a9a {
            throw_parse_error(e, MESSAGE_MALFORMED_TEXTURES);
        }
        let slot = word_slot(e, t + 0x60, index);
        let flag = u8::from(typed_call!(
            FAMILY,
            0x00b0_6180,
            super::speedtreert::parse_bool(e, file)
        ));
        let info = e.mem.u32(slot);
        e.mem.set_u8(info + 0x1E, flag);
        if parse_int(e, file) != 0x3a9b {
            throw_parse_error(e, MESSAGE_MALFORMED_TEXTURES);
        }
        let slot = word_slot(e, t + 0x60, index);
        let value = parse_float(e, file);
        let info = e.mem.u32(slot);
        e.mem.set_f32(info + 0x20, value);
        index += 1;
    }
}

// Typed from 00b2d2e0
/// `CTreeEngine::ParseFlareInfo` (Xbox PDB; the stack argument is the tree file): for each
/// branch info the tags `0x3E82` (a float into `+0x24`, `m_fSegmentPackingExponent`), `0x3E83`
/// (an int into `+0x28`, `m_nNumFlares`), `0x3E84` (`+0x2C`), `0x3E85` (`+0x30`), `0x3E86`
/// (`+0x34`), `0x3E87` (`+0x38`), `0x3E88` (`+0x3C`), `0x3E89` (`+0x40`), `0x3E8A` (`+0x44`),
/// `0x3E8B` (`+0x48`) and `0x3E8C` (`+0x4C`), each followed by a float (the first seven stored
/// through the element slot taken before the read, the last four through the checked access
/// `00b31230` taken after it); then the end tag `0x3E81`. Any other tag throws `"malformed
/// flare info"`.
pub fn parse_flare_info(e: &mut Engine, this: Ptr, file: Ptr) {
    let t = this.addr();
    let mut index = 0u32;
    loop {
        if index >= word_count(e, t + 0x60) {
            if parse_int(e, file) != 0x3e81 {
                throw_parse_error(e, MESSAGE_MALFORMED_FLARE);
            }
            return;
        }
        if parse_int(e, file) != 0x3e82 {
            throw_parse_error(e, MESSAGE_MALFORMED_FLARE);
        }
        let slot = word_slot(e, t + 0x60, index);
        let value = parse_float(e, file);
        let info = e.mem.u32(slot);
        e.mem.set_f32(info + 0x24, value);
        if parse_int(e, file) != 0x3e83 {
            throw_parse_error(e, MESSAGE_MALFORMED_FLARE);
        }
        let slot = word_slot(e, t + 0x60, index);
        let count = parse_int(e, file);
        let info = e.mem.u32(slot);
        e.mem.set_i32(info + 0x28, count);
        // The flare floats with their tags: the first five through a slot taken before the read.
        if parse_int(e, file) != 0x3e84 {
            throw_parse_error(e, MESSAGE_MALFORMED_FLARE);
        }
        for (field, next_tag) in [
            (0x2cu32, 0x3e85),
            (0x30, 0x3e86),
            (0x34, 0x3e87),
            (0x38, 0x3e88),
            (0x3c, 0x3e89),
        ] {
            let slot = word_slot(e, t + 0x60, index);
            let value = parse_float(e, file);
            let info = e.mem.u32(slot);
            e.mem.set_f32(info + field, value);
            if parse_int(e, file) != next_tag {
                throw_parse_error(e, MESSAGE_MALFORMED_FLARE);
            }
        }
        for (field, next_tag) in [(0x40u32, 0x3e8a), (0x44, 0x3e8b), (0x48, 0x3e8c)] {
            let value = parse_float(e, file);
            let stored = x87_store32(f64::from(value));
            let slot = typed_call!(
                FAMILY,
                0x00b3_1230,
                super::strip_vectors::word_element_at(e, Ptr::new(t + 0x60), index)
            );
            let info = e.mem.u32(slot);
            e.mem.set_u32(info + field, x87_quiet_bits(stored));
            if parse_int(e, file) != next_tag {
                throw_parse_error(e, MESSAGE_MALFORMED_FLARE);
            }
        }
        let value = parse_float(e, file);
        let stored = x87_store32(f64::from(value));
        let slot = typed_call!(
            FAMILY,
            0x00b3_1230,
            super::strip_vectors::word_element_at(e, Ptr::new(t + 0x60), index)
        );
        let info = e.mem.u32(slot);
        e.mem.set_u32(info + 0x4C, x87_quiet_bits(stored));
        index += 1;
    }
}

// Typed from 00b2db10
/// The assignment of the leaf texture vector (`std::vector<SIdvLeafTexture>::operator=`; the
/// elements are 0x54 bytes): nothing for itself; an empty
/// source clears (`00b2df90`); a source with more elements than the destination either fits the
/// capacity (the first part is assigned over the existing elements, `00b2e3f0`, the rest
/// constructed after them, `00b2e570`) or needs new storage (the old elements destroyed,
/// `00b2e140`, and freed, the buy `00b2e080` and the construction `00b2e570`); a source no
/// larger is assigned over the start (`00b2e500`), the surplus destroyed (`00b2e140`) and the
/// end set. Returns `this`.
pub fn assign_leaf_textures(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let v = this.addr();
    let o = other.addr();
    if v == o {
        return this;
    }
    let other_count = vector_len(e, o, 0x54);
    if other_count == 0 {
        typed_call!(
            FAMILY,
            0x00b2_df90,
            super::vector_storage::clear_string_records(e, this.cast())
        );
        return this;
    }
    if vector_len(e, v, 0x54) < other_count {
        let capacity = if first_of(e, v) == 0 {
            0
        } else {
            (e.mem.u32(v + 0x14).wrapping_sub(first_of(e, v)) as i32 / 0x54) as u32
        };
        if other_count <= capacity {
            let middle = vector_len(e, v, 0x54)
                .wrapping_mul(0x54)
                .wrapping_add(first_of(e, o));
            let (other_first, dest) = (first_of(e, o), first_of(e, v));
            typed_call!(
                FAMILY,
                0x00b2_e3f0,
                super::geometry_storage::assign_range(e, other_first, middle, dest)
            );
            let (other_last, last) = (last_of(e, o), last_of(e, v));
            let end = typed_call!(
                FAMILY,
                0x00b2_e570,
                super::geometry_storage::construct_range(
                    e,
                    middle,
                    other_last,
                    last,
                    v + 8,
                    0u32,
                    0u32
                )
            );
            e.mem.set_u32(v + 0x10, end);
        } else {
            if first_of(e, v) != 0 {
                let (first, last) = (first_of(e, v), last_of(e, v));
                typed_call!(
                    FAMILY,
                    0x00b2_e140,
                    super::vector_storage::destroy_string_range(e, this.cast(), first, last)
                );
                let block = first_of(e, v);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            let count = vector_len(e, o, 0x54);
            if typed_call!(
                FAMILY,
                0x00b2_e080,
                super::vector_storage::buy_string_records(e, this.cast(), count)
            ) {
                let (other_first, other_last) = (first_of(e, o), last_of(e, o));
                let dest = first_of(e, v);
                let end = typed_call!(
                    FAMILY,
                    0x00b2_e570,
                    super::geometry_storage::construct_range(
                        e,
                        other_first,
                        other_last,
                        dest,
                        v + 8,
                        0u32,
                        0u32
                    )
                );
                e.mem.set_u32(v + 0x10, end);
            }
        }
    } else {
        let (other_first, other_last, dest) = (first_of(e, o), last_of(e, o), first_of(e, v));
        let end = typed_call!(
            FAMILY,
            0x00b2_e500,
            super::geometry_storage::copy_elements(e, other_first, other_last, dest, 0, 0, 0)
        );
        let last = last_of(e, v);
        typed_call!(
            FAMILY,
            0x00b2_e140,
            super::vector_storage::destroy_string_range(e, this.cast(), end, last)
        );
        let new_last = vector_len(e, o, 0x54)
            .wrapping_mul(0x54)
            .wrapping_add(first_of(e, v));
        e.mem.set_u32(v + 0x10, new_last);
    }
    this
}

// Typed from 00b2def0
/// The checked erase of the one 32-bit element at the iterator position `position` (the engine
/// map gives it no name; the iterator's proxy word, at word 2, is not read): moves the later
/// elements down (`00b42e50`: from `position + 4` to the end, to `position`), shortens the
/// vector by one element and writes the iterator at the same position to `out` (a position
/// outside the shortened vector takes the invalid-parameter path). Returns `out`.
pub fn erase_word(e: &mut Engine, this: Ptr, out: Ptr, _unused_2: u32, position: u32) -> Ptr {
    let v = this.addr();
    let end = last_of(e, v);
    typed_call!(
        FAMILY,
        0x00b4_2e50,
        checked_vectors::move_words(e, position.wrapping_add(4), end, position)
    );
    let end = last_of(e, v);
    e.mem.set_u32(v + 0x10, end.wrapping_sub(4));
    e.mem.set_u32(out.addr(), 0);
    if v == 0 || first_of(e, v) > position || position > last_of(e, v) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(v);
    e.mem.set_u32(out.addr(), proxy);
    e.mem.set_u32(out.addr() + 4, position);
    out
}

// Typed from 00b2e1b0
/// The tidy of a vector of 8-byte elements: with storage,
/// walks the elements (nothing to destroy) and frees the block, then zeroes the first, last and
/// end pointers. (The element count the exe also computes is not used.)
pub fn tidy_pair_vector(e: &mut Engine, this: Ptr) {
    let v = this.addr();
    if first_of(e, v) != 0 {
        let mut cursor = first_of(e, v);
        while cursor != last_of(e, v) {
            cursor = cursor.wrapping_add(8);
        }
        let block = first_of(e, v);
        e.call(OPERATOR_DELETE, &args![block]);
    }
    e.mem.set_u32(v + 0x0C, 0);
    e.mem.set_u32(v + 0x10, 0);
    e.mem.set_u32(v + 0x14, 0);
}
