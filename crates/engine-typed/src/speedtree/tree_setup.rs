//! Tree engine construction and the checked iterators of its word vectors.

use super::branch::INVALID_PARAMETER;
use super::{
    camera,
    file_access::{self, FileAccess},
    idv_random, wind, FAMILY,
};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

const TREE_ENGINE_VTABLE: u32 = 0x010a_5670;
const MINUS_ONE: u32 = 0x0101_2054;
const HALF: u32 = 0x0101_6248;
const THREE_TENTHS: u32 = 0x0101_7870;
const FIVE_HUNDREDTHS: u32 = 0x0101_81bc;
const QUARTER: u32 = 0x0101_622c;

fn check_position(e: &mut Engine, iterator: u32) {
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(iterator);
    let container = if proxy == 0 { 0 } else { e.mem.u32(proxy) };
    if e.mem.u32(iterator.wrapping_add(4)) >= e.mem.u32(container.wrapping_add(0x10)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

// Typed from 00b2ab50
/// Dereferences a checked word iterator. A null proxy or a position at or past the vector end
/// invokes the CRT invalid-parameter handler before reading the current position.
pub fn iterator_deref(e: &mut Engine, this: Ptr) -> u32 {
    check_position(e, this.addr());
    e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 00b2abc0
/// Advances a checked word iterator by four bytes and returns it. Checks for a null proxy or a
/// position at or past the vector end before advancing.
pub fn iterator_next(e: &mut Engine, this: Ptr) -> Ptr {
    check_position(e, this.addr());
    let field = this.addr().wrapping_add(4);
    e.mem.set_u32(field, e.mem.u32(field).wrapping_add(4));
    this
}

// Typed from 00b2ac30
/// Compares the positions of two checked word iterators. A null or mismatched proxy invokes
/// the CRT invalid-parameter handler before the position comparison.
pub fn iterators_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let proxy = e.mem.u32(this.addr());
    if proxy == 0 || proxy != e.mem.u32(other.addr()) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(this.addr().wrapping_add(4)) == e.mem.u32(other.addr().wrapping_add(4))
}

// Typed from 00b2ac80
/// `CTreeEngine::CTreeEngine` constructs the camera base, random generator, tree and leaf info,
/// checked vectors and wind info. Sets six branch LOD levels, attaches the supplied geometry and
/// initializes the wind strength to 0.25. Returns the tree engine.
///
/// The exception frame is not translated.
pub fn construct(e: &mut Engine, this: Ptr, geometry: u32) -> Ptr {
    let at = |offset| this.addr().wrapping_add(offset);
    typed_call!(FAMILY, 0x00b3_f030, camera::construct_camera(e, this));
    e.mem.set_u32(at(0), TREE_ENGINE_VTABLE);
    e.mem.set_f32(at(0x10), 1.0);
    e.mem.set_f32(at(0x14), 1.0);
    e.mem
        .set_u32(at(0x18), x87_quiet_bits(e.mem.u32(MINUS_ONE)));
    e.mem.set_u32(at(0x1c), 0);
    typed_call!(
        FAMILY,
        0x00b3_f100,
        idv_random::cidv_random_constructor(e, Ptr::new(at(0x20)))
    );
    e.mem.set_u8(at(0x21), 1);
    typed_call!(
        FAMILY,
        0x00b4_0a60,
        super::leaf_reduction::construct_tree_info(e, Ptr::new(OneWord::one_word(at(0x24))))
    );
    e.mem.set_u32(at(0x58), 0);
    e.mem.set_u32(at(0x5c), 0);
    typed_call!(
        FAMILY,
        0x00b1_7db0,
        super::branch_sort::construct_word_vector(e, Ptr::new(OneWord::one_word(at(0x60))))
    );
    e.mem.set_u32(at(0x78), 6);
    typed_call!(
        FAMILY,
        0x00b1_7db0,
        super::branch_sort::construct_word_vector(e, Ptr::new(OneWord::one_word(at(0x7c))))
    );
    typed_call!(
        FAMILY,
        0x00b3_cd60,
        super::extents::construct_owner(e, Ptr::new(OneWord::one_word(at(0x94))))
    );
    e.mem.set_u32(at(0xec), 0);
    e.mem.set_u8(at(0xf0), 0);
    e.mem.set_u32(at(0xf4), x87_quiet_bits(e.mem.u32(HALF)));
    e.mem.set_f32(at(0xf8), 1.0);
    e.mem
        .set_u32(at(0xfc), x87_quiet_bits(e.mem.u32(THREE_TENTHS)));
    e.mem.set_u32(at(0x100), 0);
    e.mem
        .set_u32(at(0x104), x87_quiet_bits(e.mem.u32(FIVE_HUNDREDTHS)));
    e.mem.set_u32(at(0x108), 1);
    typed_call!(
        FAMILY,
        0x00b4_0850,
        wind::construct_info(e, Ptr::new(at(0x10c)))
    );
    e.mem.set_u32(at(0x5c), geometry);
    typed_call!(
        FAMILY,
        0x00b2_bc70,
        super::treeengine::set_wind_strength(
            e,
            this.cast(),
            f32::from_bits(x87_quiet_bits(e.mem.u32(QUARTER)))
        )
    );
    this
}

// Typed from 00b2daf0
/// Uses `CTreeFileAccess::ParseInt` (Xbox PDB) to read one tree file word and stores it in
/// `CTreeEngine` at `+0x54`.
pub fn parse_tree_word(e: &mut Engine, this: Ptr, file: Ptr<FileAccess>) {
    let value = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, file));
    e.mem.set_i32(this.addr().wrapping_add(0x54), value);
}
