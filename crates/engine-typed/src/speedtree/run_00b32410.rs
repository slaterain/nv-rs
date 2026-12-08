//! Native SpeedTree checked-iterator `std::vector` instantiations for 16-bit elements, 32-bit
//! elements and nested vectors of both, plus `CWindEngine`'s constructor and wind-strength /
//! wind-info setters (`00b32410`–`00b37510`).
//!
//! **Floats.** The three `CWindEngine` functions (`00b373c0`, `00b37470`, `00b37510`) keep the
//! exe's x87 steps through `engine_core::x87`, rounding at each float store and matching both
//! thread control words (`MAIN_THREAD` 24-bit and `OTHER_THREADS` 53-bit) bit-for-bit.
//! ADR-0013 leaves the vector helpers' destructor-only unwind frames out.

use super::run_00b0eca0::{throw_vector_too_long, CheckedIterator, StlVector};
use super::{branch, spline, FAMILY};
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// Global operator new/delete and CRT helpers outside this batch.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MEMMOVE_S: u32 = 0x00ec_7ce3;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const ALLOCATE_PROXY: u32 = 0x0044_d670;
const ADVANCE_WORD_ITERATOR_INSERT: u32 = 0x00ac_1000;
const WORD_INSERT_N_ONE: u32 = 0x00ab_c320;
const WORD_UNINIT_COPY_CHECKED: u32 = 0x00b2_4960;
/// `std::bad_alloc` throw constants.
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// Maximum element counts (`max_size`).
const SHORT_LIMIT: u32 = 0x7fff_ffff;
const VECTORS_LIMIT: u32 = 0x0aaa_aaaa;
const VECTOR_SIZE: u32 = 0x18;
/// `CWindEngine` global time and read-only float constants.
const WIND_TIME: u32 = 0x011f_8d80;
const LEAF_FREQUENCY_SCALE: u32 = 0x010a_5784;
const LEAF_THROW_SCALE: u32 = 0x010a_5788;
const DEFAULT_WIND_STRENGTH: u32 = 0x0101_622c;

image! {
    /// `CWindEngine` runtime layout (0x44 bytes); float fields are stored as raw `u32` bit
    /// patterns so x87 load/store quieting is preserved exactly.
    pub struct WindEngine / WindEngineImage: 0x44 {
        0x00 time_frequency_shift: u32,
        0x04 wind_strength: u32,
        0x08 branch_method: u32,
        0x0c frond_method: u32,
        0x10 leaf_method: u32,
        0x14 rocking_leaves: u8,
        0x15 padding_15: [u8; 3],
        0x18 leaf_factor_0: u32,
        0x1c leaf_factor_1: u32,
        0x20 leaf_frequency: u32,
        0x24 leaf_throw: u32,
        0x28 starting_matrix: u32,
        0x2c matrix_span: u32,
        0x30 num_leaf_angles: u32,
        0x34 rocking_angles: u32,
        0x38 rustle_angles: u32,
        0x3c speed_wind_scale_0: f32,
        0x40 speed_wind_scale_1: f32,
    }

    /// `SIdvWindInfo` fields read by `CWindEngine::SetWindInfo`.
    pub struct WindInfo / WindInfoImage: 0x1c {
        0x00 leaf_factor_0: u32,
        0x04 leaf_factor_1: u32,
        0x08 padding_08: [u32; 4],
        0x18 strength: u32,
    }
}

/// Which inner vector element type a nested vector-of-vectors holds.
#[derive(Clone, Copy)]
enum InnerKind {
    Short,
    Word,
}

/// Element count between `first` and `last` (`+0x10`) or `end` (`+0x14`).
fn vector_len(e: &Engine, vector: Ptr<StlVector>, element_size: i32) -> u32 {
    let bytes = e
        .get(vector, StlVector::last)
        .wrapping_sub(e.get(vector, StlVector::first)) as i32;
    if element_size.count_ones() == 1 {
        (bytes >> element_size.trailing_zeros()) as u32
    } else {
        (bytes / element_size) as u32
    }
}

/// Element capacity of a vector: 0 when unallocated, otherwise `(end - first) / element_size`.
fn vector_capacity(e: &Engine, vector: Ptr<StlVector>, element_size: i32) -> u32 {
    let first = e.get(vector, StlVector::first);
    if first == 0 {
        0
    } else {
        let bytes = e.get(vector, StlVector::end).wrapping_sub(first) as i32;
        if element_size.count_ones() == 1 {
            (bytes >> element_size.trailing_zeros()) as u32
        } else {
            (bytes / element_size) as u32
        }
    }
}

/// Zeroes a vector's `first`, `last` and `end` pointers.
pub(super) fn clear_pointers(e: &mut Engine, vector: Ptr<StlVector>) {
    e.set(vector, StlVector::first, 0);
    e.set(vector, StlVector::last, 0);
    e.set(vector, StlVector::end, 0);
}

/// Checks that `position` lies in `[first, last]` of `vector` and returns its container proxy.
fn checked_iterator_proxy(e: &mut Engine, vector: Ptr<StlVector>, position: u32) -> u32 {
    if vector.is_null()
        || e.get(vector, StlVector::first) > position
        || position > e.get(vector, StlVector::last)
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.get(vector, StlVector::proxy)
}

/// Throws `std::bad_alloc` built from a null message pointer.
fn throw_bad_alloc(e: &mut Engine) -> ! {
    e.with_stack(4, |e, message| {
        e.mem.set_u32(message.addr(), 0);
        e.with_stack(0x0c, |e, exception| {
            e.call(EXCEPTION_FROM_MESSAGE, &args![exception, message]);
            e.mem.set_u32(exception.addr(), BAD_ALLOC_VTABLE);
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
    });
    unreachable!("_CxxThrowException does not return")
}

/// Allocates `count * size` bytes via `operator new`, throwing `std::bad_alloc` on overflow.
pub(super) fn allocate_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    if count != 0 && 0xffff_ffffu32 / count < size {
        throw_bad_alloc(e);
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(size)]).u32()
}

/// Calls `memmove_s(destination, bytes, source, bytes)`.
pub(super) fn move_bytes(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    e.call(MEMMOVE_S, &args![destination, bytes, source, bytes]);
}

/// Allocates a container proxy block and links it back to `this`.
pub(super) fn construct_proxy(e: &mut Engine, this: Ptr<StlVector>) {
    let block = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    let proxy = if block != 0 {
        e.mem.set_u32(block, this.addr());
        block
    } else {
        0
    };
    e.set(this, StlVector::proxy, proxy);
}

/// Calls the inner vector's tidy helper.
fn call_inner_tidy(e: &mut Engine, kind: InnerKind, vector: Ptr<StlVector>) {
    match kind {
        InnerKind::Short => typed_call!(FAMILY, 0x00b3_4d90, short_vector_tidy(e, vector)),
        InnerKind::Word => {
            typed_call!(
                FAMILY,
                0x00b1_7f50,
                super::branch_sort::tidy_words(e, vector.cast())
            );
        }
    }
}

/// Calls the inner vector's copy constructor.
fn call_inner_copy_construct(
    e: &mut Engine,
    kind: InnerKind,
    dest: Ptr<StlVector>,
    source: Ptr<StlVector>,
) {
    match kind {
        InnerKind::Short => {
            typed_call!(
                FAMILY,
                0x00b3_57d0,
                short_vector_copy_construct(e, dest, source)
            );
        }
        InnerKind::Word => {
            typed_call!(
                FAMILY,
                0x00b3_55d0,
                word_vector_copy_construct(e, dest, source)
            );
        }
    }
}

/// Calls the inner vector's assignment operator.
fn call_inner_assign(
    e: &mut Engine,
    kind: InnerKind,
    dest: Ptr<StlVector>,
    source: Ptr<StlVector>,
) {
    match kind {
        InnerKind::Short => {
            typed_call!(FAMILY, 0x00b3_6600, short_vector_assign(e, dest, source));
        }
        InnerKind::Word => {
            typed_call!(FAMILY, 0x00b3_6330, word_vector_assign(e, dest, source));
        }
    }
}

/// Calls the inner vector's swap helper.
fn call_inner_swap(e: &mut Engine, kind: InnerKind, dest: Ptr<StlVector>, source: Ptr<StlVector>) {
    match kind {
        InnerKind::Short => typed_call!(FAMILY, 0x00b3_7190, short_vector_swap(e, dest, source)),
        InnerKind::Word => typed_call!(FAMILY, 0x00b3_6f60, word_vector_swap(e, dest, source)),
    }
}

/// Calls the inner vector's default constructor.
fn call_inner_default_construct(e: &mut Engine, kind: InnerKind, vector: Ptr<StlVector>) {
    match kind {
        InnerKind::Short => {
            typed_call!(
                FAMILY,
                0x00b3_36a0,
                short_vector_default_construct(e, vector)
            );
        }
        InnerKind::Word => {
            typed_call!(
                FAMILY,
                0x00b1_7db0,
                super::branch_sort::construct_word_vector(e, vector.cast())
            );
        }
    }
}

/// Calls the outer vector's range-destroy helper.
fn call_destroy_range(
    e: &mut Engine,
    kind: InnerKind,
    this: Ptr<StlVector>,
    first: u32,
    last: u32,
) {
    match kind {
        InnerKind::Short => {
            typed_call!(
                FAMILY,
                0x00b3_2bb0,
                short_vectors_destroy_range(e, this, first, last)
            );
        }
        InnerKind::Word => {
            typed_call!(
                FAMILY,
                0x00b3_3110,
                word_vectors_destroy_range(e, this, first, last)
            );
        }
    }
}

/// Calls the outer vector's uninitialised fill helper.
fn call_vectors_uninit_fill(
    e: &mut Engine,
    kind: InnerKind,
    dest: u32,
    count: u32,
    value: u32,
    allocator: u32,
) {
    match kind {
        InnerKind::Short => {
            typed_call!(
                FAMILY,
                0x00b3_60a0,
                short_vectors_uninit_fill_n(e, dest, count, value, allocator, 0, 0)
            );
        }
        InnerKind::Word => {
            typed_call!(
                FAMILY,
                0x00b3_61b0,
                word_vectors_uninit_fill_n(e, dest, count, value, allocator, 0, 0)
            );
        }
    }
}

/// Calls the outer vector's uninitialised move helper.
fn call_vectors_uninit_move(
    e: &mut Engine,
    kind: InnerKind,
    first: u32,
    last: u32,
    dest: u32,
    allocator: u32,
) -> u32 {
    match kind {
        InnerKind::Short => typed_call!(
            FAMILY,
            0x00b3_6bf0,
            short_vectors_uninit_move(e, first, last, dest, allocator, 0, 0)
        ),
        InnerKind::Word => typed_call!(
            FAMILY,
            0x00b3_6d70,
            word_vectors_uninit_move(e, first, last, dest, allocator, 0, 0)
        ),
    }
}

/// Calls the outer vector's backward move helper.
fn call_vectors_move_backward(
    e: &mut Engine,
    kind: InnerKind,
    first: u32,
    last: u32,
    dest_end: u32,
) -> u32 {
    match kind {
        InnerKind::Short => typed_call!(
            FAMILY,
            0x00b3_5ce0,
            short_vectors_move_backward(e, first, last, dest_end)
        ),
        InnerKind::Word => typed_call!(
            FAMILY,
            0x00b3_5da0,
            word_vectors_move_backward(e, first, last, dest_end)
        ),
    }
}

/// Calls the outer vector's `_Insert_n` helper.
fn call_vectors_insert_n(
    e: &mut Engine,
    kind: InnerKind,
    this: Ptr<StlVector>,
    proxy: u32,
    position: u32,
    count: u32,
    value: u32,
) {
    match kind {
        InnerKind::Short => typed_call!(
            FAMILY,
            0x00b3_3bd0,
            short_vectors_insert_n(e, this, proxy, position, count, value)
        ),
        InnerKind::Word => typed_call!(
            FAMILY,
            0x00b3_4450,
            word_vectors_insert_n(e, this, proxy, position, count, value)
        ),
    }
}

/// Calls the outer vector's erase helper.
fn call_vectors_erase(
    e: &mut Engine,
    kind: InnerKind,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    first: (u32, u32),
    last: (u32, u32),
) {
    match kind {
        InnerKind::Short => {
            typed_call!(
                FAMILY,
                0x00b3_2ad0,
                short_vectors_erase(e, this, out, first.0, first.1, last.0, last.1)
            );
        }
        InnerKind::Word => {
            typed_call!(
                FAMILY,
                0x00b3_3030,
                word_vectors_erase(e, this, out, first.0, first.1, last.0, last.1)
            );
        }
    }
}

/// Shared checked erase of `[first, last)` for vectors of scalars or nested vectors.
enum EraseKind {
    ShortElement,
    WordElement,
    Nested(InnerKind),
}

fn erase_range(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    first: u32,
    last: u32,
    kind: EraseKind,
) -> Ptr<CheckedIterator> {
    let first_proxy = checked_iterator_proxy(e, this, first);
    let last_proxy = checked_iterator_proxy(e, this, last);
    let differ = e.with_stack(0x10, |e, pairs| {
        let first_pair = pairs.addr();
        let last_pair = pairs.addr().wrapping_add(8);
        e.mem.set_u32(first_pair, first_proxy);
        e.mem.set_u32(first_pair.wrapping_add(4), first);
        e.mem.set_u32(last_pair, last_proxy);
        e.mem.set_u32(last_pair.wrapping_add(4), last);
        typed_call!(
            FAMILY,
            0x00b1_6830,
            super::flare_vectors::iterators_differ(e, Ptr::new(first_pair), Ptr::new(last_pair))
        )
    });
    if differ {
        let end = e.get(this, StlVector::last);
        let new_end = match kind {
            EraseKind::ShortElement => {
                typed_call!(FAMILY, 0x00b3_5c30, short_copy(e, last, end, first))
            }
            EraseKind::WordElement => typed_call!(
                FAMILY,
                0x00b4_2e50,
                super::checked_vectors::move_words(e, last, end, first)
            ),
            EraseKind::Nested(InnerKind::Short) => {
                typed_call!(
                    FAMILY,
                    0x00b3_5a90,
                    short_vectors_assign_range(e, last, end, first)
                )
            }
            EraseKind::Nested(InnerKind::Word) => {
                typed_call!(
                    FAMILY,
                    0x00b3_5b60,
                    word_vectors_assign_range(e, last, end, first)
                )
            }
        };
        if let EraseKind::Nested(inner) = kind {
            let old_end = e.get(this, StlVector::last);
            call_destroy_range(e, inner, this, new_end, old_end);
        }
        e.set(this, StlVector::last, new_end);
    }
    e.set(out, CheckedIterator::proxy, first_proxy);
    e.set(out, CheckedIterator::position, first);
    out
}

/// Shared constructor for a vector of `count` copies of a nested vector at `value`.
fn construct_vectors(
    e: &mut Engine,
    this: Ptr<StlVector>,
    count: u32,
    value: u32,
    kind: InnerKind,
) {
    if typed_call!(
        FAMILY,
        0x00b1_f590,
        super::vector_storage::buy_records(e, this.cast(), count)
    ) {
        let first = e.get(this, StlVector::first);
        call_vectors_uninit_fill(e, kind, first, count, value, this.addr().wrapping_add(8));
        e.set(
            this,
            StlVector::last,
            count.wrapping_mul(VECTOR_SIZE).wrapping_add(first),
        );
    }
}

/// Shared `resize(new_size, value)` for a nested vector passed by value as six 32-bit words.
fn resize_vectors(
    e: &mut Engine,
    kind: InnerKind,
    this: Ptr<StlVector>,
    new_size: u32,
    value: [u32; 6],
) {
    e.with_stack(VECTOR_SIZE, |e, slot| {
        for (i, word) in (0u32..).zip(value) {
            let offset = i.wrapping_mul(4);
            e.mem.set_u32(slot.addr().wrapping_add(offset), word);
        }
        let value_ptr: Ptr<StlVector> = slot.cast();
        let len = vector_len(e, this, VECTOR_SIZE as i32);
        if len < new_size {
            let last = e.get(this, StlVector::last);
            let proxy = checked_iterator_proxy(e, this, last);
            let count = new_size.wrapping_sub(vector_len(e, this, VECTOR_SIZE as i32));
            call_vectors_insert_n(e, kind, this, proxy, last, count, value_ptr.addr());
        } else if new_size < len {
            let last = e.get(this, StlVector::last);
            let last_proxy = checked_iterator_proxy(e, this, last);
            let first = e.get(this, StlVector::first);
            let first_proxy = checked_iterator_proxy(e, this, first);
            let advanced = e.with_stack(8, |e, pair| {
                e.mem.set_u32(pair.addr(), first_proxy);
                e.mem.set_u32(pair.addr().wrapping_add(4), first);
                typed_call!(
                    FAMILY,
                    0x00b1_6890,
                    super::flare_vectors::advance_flares(e, pair.cast(), new_size)
                );
                (
                    e.mem.u32(pair.addr()),
                    e.mem.u32(pair.addr().wrapping_add(4)),
                )
            });
            e.with_stack(8, |e, out| {
                call_vectors_erase(e, kind, this, out.cast(), advanced, (last_proxy, last));
            });
        }
        call_inner_tidy(e, kind, value_ptr);
        let proxy = e.get(value_ptr, StlVector::proxy);
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
}

/// Shared destruction of nested vectors in `[first, last)`.
fn destroy_vectors(e: &mut Engine, kind: InnerKind, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        let elem_ptr = Ptr::<StlVector>::new(element);
        call_inner_tidy(e, kind, elem_ptr);
        let proxy = e.get(elem_ptr, StlVector::proxy);
        e.call(OPERATOR_DELETE, &args![proxy]);
        element = element.wrapping_add(VECTOR_SIZE);
    }
}

/// Shared tidy of a nested vector of vectors.
fn tidy_vectors(e: &mut Engine, this: Ptr<StlVector>, kind: InnerKind) {
    let first = e.get(this, StlVector::first);
    if first != 0 {
        let last = e.get(this, StlVector::last);
        call_destroy_range(e, kind, this, first, last);
        e.call(OPERATOR_DELETE, &args![first]);
    }
    clear_pointers(e, this);
}

/// Shared `_Insert_n` for a nested vector of vectors.
fn insert_vectors(
    e: &mut Engine,
    kind: InnerKind,
    this: Ptr<StlVector>,
    position: u32,
    count: u32,
    value: u32,
) {
    let allocator = this.addr().wrapping_add(8);
    let mut capacity = vector_capacity(e, this, VECTOR_SIZE as i32);
    if count == 0 {
        return;
    }
    let limit = VECTORS_LIMIT.max(1);
    if limit.wrapping_sub(vector_len(e, this, VECTOR_SIZE as i32)) < count {
        typed_call!(FAMILY, 0x00b0_fb80, throw_vector_too_long(e));
        return;
    }
    if capacity < vector_len(e, this, VECTOR_SIZE as i32).wrapping_add(count) {
        capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = vector_len(e, this, VECTOR_SIZE as i32).wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let storage = typed_call!(
            FAMILY,
            0x00b2_3aa0,
            super::frond_vectors::allocate_vectors(e, capacity, 0u32)
        );
        let first = e.get(this, StlVector::first);
        let moved = call_vectors_uninit_move(e, kind, first, position, storage, allocator);
        call_vectors_uninit_fill(e, kind, moved, count, value, allocator);
        let filled = count.wrapping_mul(VECTOR_SIZE).wrapping_add(moved);
        let last = e.get(this, StlVector::last);
        call_vectors_uninit_move(e, kind, position, last, filled, allocator);
        let new_size = vector_len(e, this, VECTOR_SIZE as i32).wrapping_add(count);
        if e.get(this, StlVector::first) != 0 {
            let first = e.get(this, StlVector::first);
            let last = e.get(this, StlVector::last);
            call_destroy_range(e, kind, this, first, last);
            let block = e.get(this, StlVector::first);
            e.call(OPERATOR_DELETE, &args![block]);
        }
        e.set(
            this,
            StlVector::end,
            capacity.wrapping_mul(VECTOR_SIZE).wrapping_add(storage),
        );
        e.set(
            this,
            StlVector::last,
            new_size.wrapping_mul(VECTOR_SIZE).wrapping_add(storage),
        );
        e.set(this, StlVector::first, storage);
    } else if ((e.get(this, StlVector::last).wrapping_sub(position) as i32 / VECTOR_SIZE as i32)
        as u32)
        < count
    {
        e.with_stack(VECTOR_SIZE, |e, temp| {
            let temp_vec: Ptr<StlVector> = temp.cast();
            call_inner_copy_construct(e, kind, temp_vec, Ptr::new(value));
            let last = e.get(this, StlVector::last);
            let target = count.wrapping_mul(VECTOR_SIZE).wrapping_add(position);
            call_vectors_uninit_move(e, kind, position, last, target, allocator);
            let following = (e.get(this, StlVector::last).wrapping_sub(position) as i32
                / VECTOR_SIZE as i32) as u32;
            let surplus = count.wrapping_sub(following);
            let end = e.get(this, StlVector::last);
            call_vectors_uninit_fill(e, kind, end, surplus, temp_vec.addr(), allocator);
            let new_end = count
                .wrapping_mul(VECTOR_SIZE)
                .wrapping_add(e.get(this, StlVector::last));
            e.set(this, StlVector::last, new_end);
            let stop = e
                .get(this, StlVector::last)
                .wrapping_sub(count.wrapping_mul(VECTOR_SIZE));
            let mut cursor = position;
            while cursor != stop {
                call_inner_assign(e, kind, Ptr::new(cursor), temp_vec);
                cursor = cursor.wrapping_add(VECTOR_SIZE);
            }
            call_inner_tidy(e, kind, temp_vec);
            typed_call!(FAMILY, 0x00b3_9460, spline::fn_00b39460(e, temp_vec.cast()));
        });
    } else {
        e.with_stack(VECTOR_SIZE, |e, temp| {
            let temp_vec: Ptr<StlVector> = temp.cast();
            call_inner_copy_construct(e, kind, temp_vec, Ptr::new(value));
            let last = e.get(this, StlVector::last);
            let tail = last.wrapping_sub(count.wrapping_mul(VECTOR_SIZE));
            let end = call_vectors_uninit_move(
                e,
                kind,
                tail,
                last,
                e.get(this, StlVector::last),
                allocator,
            );
            e.set(this, StlVector::last, end);
            call_vectors_move_backward(e, kind, position, tail, last);
            let stop = count.wrapping_mul(VECTOR_SIZE).wrapping_add(position);
            let mut cursor = position;
            while cursor != stop {
                call_inner_assign(e, kind, Ptr::new(cursor), temp_vec);
                cursor = cursor.wrapping_add(VECTOR_SIZE);
            }
            call_inner_tidy(e, kind, temp_vec);
            let proxy = e.get(temp_vec, StlVector::proxy);
            e.call(OPERATOR_DELETE, &args![proxy]);
        });
    }
}

/// Shared `resize(new_size, value)` for 16-bit and 32-bit element vectors.
fn resize_scalar_vector(
    e: &mut Engine,
    kind: InnerKind,
    this: Ptr<StlVector>,
    new_size: u32,
    value: u32,
) {
    let elem_size = match kind {
        InnerKind::Short => 2,
        InnerKind::Word => 4,
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        let len = vector_len(e, this, elem_size);
        if len < new_size {
            let last = e.get(this, StlVector::last);
            let proxy = checked_iterator_proxy(e, this, last);
            let count = new_size.wrapping_sub(vector_len(e, this, elem_size));
            match kind {
                InnerKind::Short => {
                    typed_call!(
                        FAMILY,
                        0x00b3_4e10,
                        short_vector_insert_n(e, this, proxy, last, count, slot.addr())
                    );
                }
                InnerKind::Word => {
                    typed_call!(
                        FAMILY,
                        0x00b1_6070,
                        super::flare_vectors::insert_words(
                            e,
                            this.cast(),
                            proxy,
                            last,
                            count,
                            slot.cast()
                        )
                    );
                }
            }
        } else if new_size < len {
            let last = e.get(this, StlVector::last);
            let last_proxy = checked_iterator_proxy(e, this, last);
            let first = e.get(this, StlVector::first);
            let first_proxy = checked_iterator_proxy(e, this, first);
            let advanced = e.with_stack(8, |e, pair| {
                let it: Ptr<CheckedIterator> = pair.cast();
                e.set(it, CheckedIterator::proxy, first_proxy);
                e.set(it, CheckedIterator::position, first);
                match kind {
                    InnerKind::Short => {
                        typed_call!(
                            FAMILY,
                            0x00b3_59d0,
                            checked_iterator_advance_short(e, it, new_size)
                        );
                    }
                    InnerKind::Word => {
                        typed_call!(
                            FAMILY,
                            0x00b2_e330,
                            super::geometry_storage::advance_words(e, it.cast(), new_size)
                        );
                    }
                }
                (
                    e.get(it, CheckedIterator::proxy),
                    e.get(it, CheckedIterator::position),
                )
            });
            e.with_stack(8, |e, out| {
                let out_it: Ptr<CheckedIterator> = out.cast();
                match kind {
                    InnerKind::Short => {
                        typed_call!(
                            FAMILY,
                            0x00b3_3af0,
                            short_vector_erase(
                                e, this, out_it, advanced.0, advanced.1, last_proxy, last
                            )
                        );
                    }
                    InnerKind::Word => {
                        typed_call!(
                            FAMILY,
                            0x00b3_35c0,
                            word_vector_erase(
                                e, this, out_it, advanced.0, advanced.1, last_proxy, last
                            )
                        );
                    }
                }
            });
        }
    });
}

/// Shared copy constructor for 16-bit and 32-bit element vectors.
fn copy_construct_scalar_vector(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
    kind: InnerKind,
) -> Ptr<StlVector> {
    typed_call!(
        FAMILY,
        0x00b2_0ba0,
        super::frond_vectors::construct_proxy(e, this.cast(), this.addr())
    );
    let shift = match kind {
        InnerKind::Short => 1u32,
        InnerKind::Word => 2u32,
    };
    let count = (e
        .get(other, StlVector::last)
        .wrapping_sub(e.get(other, StlVector::first)) as i32
        >> shift) as u32;
    let bought = match kind {
        InnerKind::Short => typed_call!(FAMILY, 0x00b3_4cd0, short_vector_buy(e, this, count)),
        InnerKind::Word => typed_call!(
            FAMILY,
            0x00b1_7e90,
            super::branch_sort::buy_words(e, this.cast(), count)
        ),
    };
    if bought {
        let last = e.get(other, StlVector::last);
        let last_proxy = checked_iterator_proxy(e, other, last);
        let first = e.get(other, StlVector::first);
        let first_proxy = checked_iterator_proxy(e, other, first);
        let destination = e.get(this, StlVector::first);
        let allocator = this.addr().wrapping_add(8);
        let end = match kind {
            InnerKind::Short => typed_call!(
                FAMILY,
                0x00b3_62c0,
                short_uninit_copy_checked(
                    e,
                    first_proxy,
                    first,
                    last_proxy,
                    last,
                    destination,
                    allocator
                )
            ),
            InnerKind::Word => e
                .call(
                    WORD_UNINIT_COPY_CHECKED,
                    &args![first_proxy, first, last_proxy, last, destination, allocator],
                )
                .u32(),
        };
        e.set(this, StlVector::last, end);
    }
    this
}

/// Shared assigning copy of `[first, last)` of nested vectors to `dest`.
fn assign_vectors(e: &mut Engine, kind: InnerKind, first: u32, last: u32, dest: u32) -> u32 {
    let end = ((last.wrapping_sub(first) as i32 / VECTOR_SIZE as i32) as u32)
        .wrapping_mul(VECTOR_SIZE)
        .wrapping_add(dest);
    let mut source = first;
    let mut target = dest;
    while source != last {
        call_inner_assign(e, kind, Ptr::new(target), Ptr::new(source));
        source = source.wrapping_add(VECTOR_SIZE);
        target = target.wrapping_add(VECTOR_SIZE);
    }
    end
}

/// Shared backward move of nested vectors by elementwise swap.
fn swap_vectors_backward(
    e: &mut Engine,
    kind: InnerKind,
    first: u32,
    last: u32,
    destination_end: u32,
) -> u32 {
    let start = destination_end.wrapping_sub(
        ((last.wrapping_sub(first) as i32 / VECTOR_SIZE as i32) as u32).wrapping_mul(VECTOR_SIZE),
    );
    let mut source = last;
    let mut target = destination_end;
    while first != source {
        source = source.wrapping_sub(VECTOR_SIZE);
        target = target.wrapping_sub(VECTOR_SIZE);
        call_inner_swap(e, kind, Ptr::new(target), Ptr::new(source));
    }
    start
}

/// Shared fill construction of `count` copies of a nested vector at `dest`.
fn construct_vector_copies(e: &mut Engine, kind: InnerKind, dest: u32, count: u32, value: u32) {
    let mut remaining = count;
    let mut target = dest;
    while remaining != 0 {
        if target != 0 {
            call_inner_copy_construct(e, kind, Ptr::new(target), Ptr::new(value));
        }
        target = target.wrapping_add(VECTOR_SIZE);
        remaining -= 1;
    }
}

/// Shared `operator=` for 16-bit and 32-bit element vectors.
fn assign_scalar_vector(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
    kind: InnerKind,
) -> Ptr<StlVector> {
    if this != other {
        let shift = match kind {
            InnerKind::Short => 1u32,
            InnerKind::Word => 2u32,
        };
        let other_size = (e
            .get(other, StlVector::last)
            .wrapping_sub(e.get(other, StlVector::first)) as i32
            >> shift) as u32;
        let size = (e
            .get(this, StlVector::last)
            .wrapping_sub(e.get(this, StlVector::first)) as i32
            >> shift) as u32;
        let allocator = this.addr().wrapping_add(8);
        if other_size == 0 {
            match kind {
                InnerKind::Short => {
                    typed_call!(FAMILY, 0x00b3_2540, short_vector_clear(e, this));
                }
                InnerKind::Word => {
                    typed_call!(FAMILY, 0x00b3_2350, branch::clear_ints(e, this.cast()));
                }
            }
        } else if size < other_size {
            let first = e.get(this, StlVector::first);
            let capacity = if first == 0 {
                0
            } else {
                (e.get(this, StlVector::end).wrapping_sub(first) as i32 >> shift) as u32
            };
            if capacity < other_size {
                if first != 0 {
                    e.call(OPERATOR_DELETE, &args![first]);
                }
                let bought = match kind {
                    InnerKind::Short => {
                        typed_call!(FAMILY, 0x00b3_4cd0, short_vector_buy(e, this, other_size))
                    }
                    InnerKind::Word => typed_call!(
                        FAMILY,
                        0x00b1_7e90,
                        super::branch_sort::buy_words(e, this.cast(), other_size)
                    ),
                };
                if bought {
                    let src_first = e.get(other, StlVector::first);
                    let src_last = e.get(other, StlVector::last);
                    let dst_first = e.get(this, StlVector::first);
                    let end = match kind {
                        InnerKind::Short => typed_call!(
                            FAMILY,
                            0x00b3_6ef0,
                            short_uninit_copy(e, src_first, src_last, dst_first, allocator)
                        ),
                        InnerKind::Word => typed_call!(
                            FAMILY,
                            0x00b1_77e0,
                            super::branch_sort::uninit_words(
                                e, src_first, src_last, dst_first, allocator
                            )
                        ),
                    };
                    e.set(this, StlVector::last, end);
                }
            } else {
                let current_len =
                    (e.get(this, StlVector::last)
                        .wrapping_sub(e.get(this, StlVector::first)) as i32
                        >> shift) as u32;
                let src_first = e.get(other, StlVector::first);
                let src_last = e.get(other, StlVector::last);
                let middle = src_first.wrapping_add(current_len << shift);
                let dst_first = e.get(this, StlVector::first);
                let dst_last = e.get(this, StlVector::last);
                match kind {
                    InnerKind::Short => {
                        typed_call!(
                            FAMILY,
                            0x00b3_5c30,
                            short_copy(e, src_first, middle, dst_first)
                        );
                        let end = typed_call!(
                            FAMILY,
                            0x00b3_6ef0,
                            short_uninit_copy(e, middle, src_last, dst_last, allocator)
                        );
                        e.set(this, StlVector::last, end);
                    }
                    InnerKind::Word => {
                        typed_call!(
                            FAMILY,
                            0x00b4_2e50,
                            super::checked_vectors::move_words(e, src_first, middle, dst_first)
                        );
                        let end = typed_call!(
                            FAMILY,
                            0x00b1_77e0,
                            super::branch_sort::uninit_words(
                                e, middle, src_last, dst_last, allocator
                            )
                        );
                        e.set(this, StlVector::last, end);
                    }
                }
            }
        } else {
            let src_first = e.get(other, StlVector::first);
            let src_last = e.get(other, StlVector::last);
            let dst_first = e.get(this, StlVector::first);
            match kind {
                InnerKind::Short => {
                    typed_call!(
                        FAMILY,
                        0x00b3_5c30,
                        short_copy(e, src_first, src_last, dst_first)
                    );
                }
                InnerKind::Word => {
                    typed_call!(
                        FAMILY,
                        0x00b4_2e50,
                        super::checked_vectors::move_words(e, src_first, src_last, dst_first)
                    );
                }
            }
            let end = e
                .get(this, StlVector::first)
                .wrapping_add(other_size << shift);
            e.set(this, StlVector::last, end);
        }
    }
    this
}

/// Shared uninitialised copy construction of nested vectors in `[first, last)` at `dest`.
fn construct_vectors_from(
    e: &mut Engine,
    kind: InnerKind,
    first: u32,
    last: u32,
    dest: u32,
) -> u32 {
    let mut source = first;
    let mut target = dest;
    while source != last {
        if target != 0 {
            call_inner_copy_construct(e, kind, Ptr::new(target), Ptr::new(source));
        }
        target = target.wrapping_add(VECTOR_SIZE);
        source = source.wrapping_add(VECTOR_SIZE);
    }
    target
}

/// Shared uninitialised move construction of nested vectors in `[first, last)` at `dest`.
fn move_construct_vectors(
    e: &mut Engine,
    kind: InnerKind,
    first: u32,
    last: u32,
    dest: u32,
) -> u32 {
    e.with_stack(VECTOR_SIZE, |e, temp| {
        let temp_vec: Ptr<StlVector> = temp.cast();
        call_inner_default_construct(e, kind, temp_vec);
        let mut source = first;
        let mut target = dest;
        while source != last {
            if target != 0 {
                call_inner_copy_construct(e, kind, Ptr::new(target), temp_vec);
            }
            call_inner_swap(e, kind, Ptr::new(target), Ptr::new(source));
            target = target.wrapping_add(VECTOR_SIZE);
            source = source.wrapping_add(VECTOR_SIZE);
        }
        call_inner_tidy(e, kind, temp_vec);
        let proxy = e.get(temp_vec, StlVector::proxy);
        e.call(OPERATOR_DELETE, &args![proxy]);
        target
    })
}

/// Swaps two 32-bit words in guest memory when their addresses differ.
fn swap_words(e: &mut Engine, first: u32, second: u32) {
    if first != second {
        let a = e.mem.u32(first);
        let b = e.mem.u32(second);
        e.mem.set_u32(first, b);
        e.mem.set_u32(second, a);
    }
}

/// Shared swap of two equal-allocator `std::vector` instances.
fn swap_vector_storage(e: &mut Engine, this: Ptr<StlVector>, other: Ptr<StlVector>) {
    let v = this.addr();
    let o = other.addr();
    if v == o {
        return;
    }
    swap_words(e, v, o);
    let theirs = e.get(other, StlVector::proxy);
    let ours = e.get(this, StlVector::proxy);
    swap_words(e, ours, theirs);
    for offset in [0x0c, 0x10, 0x14] {
        swap_words(e, v.wrapping_add(offset), o.wrapping_add(offset));
    }
}

// Typed from 00b32410
/// Appends a 16-bit value to a SpeedTree geometry vector, growing it when the storage is full.
pub fn short_vector_push_back(e: &mut Engine, this: Ptr<StlVector>, value: u32) {
    let size = vector_len(e, this, 2);
    let capacity = vector_capacity(e, this, 2);
    if size < capacity {
        let end = e.get(this, StlVector::last);
        typed_call!(FAMILY, 0x00b3_6b80, short_fill_n(e, end, 1, value));
        e.set(this, StlVector::last, end.wrapping_add(2));
    } else {
        let end = e.get(this, StlVector::last);
        let proxy = checked_iterator_proxy(e, this, end);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b3_39d0,
                short_vector_insert_one(e, this, out.cast(), proxy, end, value)
            );
        });
    }
}

// Typed from 00b32540
/// Erases the contents of a 16-bit geometry vector through its checked begin and end iterators.
pub fn short_vector_clear(e: &mut Engine, this: Ptr<StlVector>) {
    let last = e.get(this, StlVector::last);
    let last_proxy = checked_iterator_proxy(e, this, last);
    let first = e.get(this, StlVector::first);
    let first_proxy = checked_iterator_proxy(e, this, first);
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00b3_3af0,
            short_vector_erase(e, this, out.cast(), first_proxy, first, last_proxy, last)
        );
    });
}

// Typed from 00b32600
/// Allocates a SpeedTree word vector and fills it with copies of the supplied 32-bit value.
pub fn word_vector_construct_fill(e: &mut Engine, this: Ptr<StlVector>, count: u32, value: u32) {
    if typed_call!(
        FAMILY,
        0x00b1_7e90,
        super::branch_sort::buy_words(e, this.cast(), count)
    ) {
        let first = e.get(this, StlVector::first);
        typed_call!(
            FAMILY,
            0x00b3_5ca0,
            word_uninit_fill_n_alloc(e, first, count, value, this.addr().wrapping_add(8))
        );
        e.set(
            this,
            StlVector::last,
            first.wrapping_add(count.wrapping_mul(4)),
        );
    }
}

// Typed from 00b326e0
/// Allocates the container proxy that ties checked iterators to their SpeedTree vector.
pub fn vector_construct_proxy(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _allocator: u32,
) -> Ptr<StlVector> {
    construct_proxy(e, this);
    this
}

// Typed from 00b32780
/// Constructs a geometry row table with copies of a supplied 16-bit row.
pub fn short_vectors_construct_fill(e: &mut Engine, this: Ptr<StlVector>, count: u32, value: u32) {
    construct_vectors(e, this, count, value, InnerKind::Short);
}

// Typed from 00b32880
/// Resizes the 16-bit strip-length rows, using and destroying a by-value row.
///
/// The sole executable caller, `00b2fb30`, builds the row directly in the callee's argument area.
/// The translated caller keeps the plain call so the row's proxy stays tied to that area.
/// That gameplay path bypasses this uniform-ABI entry.
#[allow(clippy::too_many_arguments)]
pub fn short_vectors_resize(
    e: &mut Engine,
    this: Ptr<StlVector>,
    new_size: u32,
    w0: u32,
    w1: u32,
    w2: u32,
    w3: u32,
    w4: u32,
    w5: u32,
) {
    resize_vectors(
        e,
        InnerKind::Short,
        this,
        new_size,
        [w0, w1, w2, w3, w4, w5],
    );
}

// Typed from 00b32ad0
/// Erases a range of 16-bit rows, destroys the vacated rows, and returns the next iterator.
pub fn short_vectors_erase(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr<CheckedIterator> {
    erase_range(
        e,
        this,
        out,
        first,
        last,
        EraseKind::Nested(InnerKind::Short),
    )
}

// Typed from 00b32bb0
/// Frees each 16-bit row's storage and iterator proxy in the given range.
pub fn short_vectors_destroy_range(e: &mut Engine, _this: Ptr<StlVector>, first: u32, last: u32) {
    destroy_vectors(e, InnerKind::Short, first, last);
}

// Typed from 00b32c60
/// Destroys the 16-bit rows and releases the outer vector's storage.
pub fn short_vectors_tidy(e: &mut Engine, this: Ptr<StlVector>) {
    tidy_vectors(e, this, InnerKind::Short);
}

// Typed from 00b32ce0
/// Constructs a geometry row table with copies of a supplied 32-bit row.
pub fn word_vectors_construct_fill(e: &mut Engine, this: Ptr<StlVector>, count: u32, value: u32) {
    construct_vectors(e, this, count, value, InnerKind::Word);
}

// Typed from 00b32de0
/// Resizes the 32-bit strip rows, using and destroying a by-value row.
///
/// The sole executable caller, `00b2fb30`, builds the row directly in the callee's argument area.
/// The translated caller keeps the plain call so the row's proxy stays tied to that area.
/// That gameplay path bypasses this uniform-ABI entry.
#[allow(clippy::too_many_arguments)]
pub fn word_vectors_resize(
    e: &mut Engine,
    this: Ptr<StlVector>,
    new_size: u32,
    w0: u32,
    w1: u32,
    w2: u32,
    w3: u32,
    w4: u32,
    w5: u32,
) {
    resize_vectors(e, InnerKind::Word, this, new_size, [w0, w1, w2, w3, w4, w5]);
}

// Typed from 00b33030
/// Erases a range of 32-bit rows, destroys the vacated rows, and returns the next iterator.
pub fn word_vectors_erase(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr<CheckedIterator> {
    erase_range(
        e,
        this,
        out,
        first,
        last,
        EraseKind::Nested(InnerKind::Word),
    )
}

// Typed from 00b33110
/// Frees each 32-bit row's storage and iterator proxy in the given range.
pub fn word_vectors_destroy_range(e: &mut Engine, _this: Ptr<StlVector>, first: u32, last: u32) {
    destroy_vectors(e, InnerKind::Word, first, last);
}

// Typed from 00b331c0
/// Destroys the 32-bit rows and releases the outer vector's storage.
pub fn word_vectors_tidy(e: &mut Engine, this: Ptr<StlVector>) {
    tidy_vectors(e, this, InnerKind::Word);
}

// Typed from 00b33240
/// Inserts a 32-bit geometry value and returns a checked iterator to its new location.
pub fn word_vector_insert_one(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    proxy: u32,
    position: u32,
    value: u32,
) -> Ptr<CheckedIterator> {
    let index = if vector_len(e, this, 4) == 0 {
        0
    } else {
        let first = e.get(this, StlVector::first);
        let iterator_proxy = checked_iterator_proxy(e, this, first);
        if proxy == 0 || proxy != iterator_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (position.wrapping_sub(first) as i32 >> 2) as u32
    };
    e.call(
        WORD_INSERT_N_ONE,
        &args![this, proxy, position, 1u32, value],
    );
    let first = e.get(this, StlVector::first);
    let first_proxy = checked_iterator_proxy(e, this, first);
    e.with_stack(8, |e, iterator| {
        let it: Ptr<CheckedIterator> = iterator.cast();
        e.set(it, CheckedIterator::proxy, first_proxy);
        e.set(it, CheckedIterator::position, first);
        e.call(ADVANCE_WORD_ITERATOR_INSERT, &args![it, index]);
        let proxy_out = e.get(it, CheckedIterator::proxy);
        let position_out = e.get(it, CheckedIterator::position);
        e.set(out, CheckedIterator::proxy, proxy_out);
        e.set(out, CheckedIterator::position, position_out);
    });
    out
}

// Typed from 00b33370
/// Releases a 32-bit geometry vector's storage and iterator proxy.
pub fn word_vector_destroy(e: &mut Engine, this: Ptr<StlVector>) {
    typed_call!(
        FAMILY,
        0x00b1_7f50,
        super::branch_sort::tidy_words(e, this.cast())
    );
    let proxy = e.get(this, StlVector::proxy);
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b333e0
/// Grows a 32-bit geometry vector with copies of a value or erases its excess tail.
pub fn word_vector_resize(e: &mut Engine, this: Ptr<StlVector>, new_size: u32, value: u32) {
    resize_scalar_vector(e, InnerKind::Word, this, new_size, value);
}

// Typed from 00b335c0
/// Erases a range of 32-bit geometry values and returns a checked iterator to the next value.
pub fn word_vector_erase(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr<CheckedIterator> {
    erase_range(e, this, out, first, last, EraseKind::WordElement)
}

// Typed from 00b336a0
/// Creates an empty 16-bit geometry vector with a checked-iterator proxy.
pub fn short_vector_default_construct(e: &mut Engine, this: Ptr<StlVector>) -> Ptr<StlVector> {
    construct_proxy(e, this);
    typed_call!(FAMILY, 0x00b3_4cd0, short_vector_buy(e, this, 0));
    this
}

// Typed from 00b33780
/// Releases a 16-bit geometry vector's storage and iterator proxy.
pub fn short_vector_destroy(e: &mut Engine, this: Ptr<StlVector>) {
    typed_call!(FAMILY, 0x00b3_4d90, short_vector_tidy(e, this));
    let proxy = e.get(this, StlVector::proxy);
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b337f0
/// Grows a 16-bit geometry vector with copies of a value or erases its excess tail.
pub fn short_vector_resize(e: &mut Engine, this: Ptr<StlVector>, new_size: u32, value: u32) {
    resize_scalar_vector(e, InnerKind::Short, this, new_size, value);
}

// Typed from 00b339d0
/// Inserts a 16-bit geometry value and returns a checked iterator to its new location.
pub fn short_vector_insert_one(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    proxy: u32,
    position: u32,
    value: u32,
) -> Ptr<CheckedIterator> {
    let index = if vector_len(e, this, 2) == 0 {
        0
    } else {
        let first = e.get(this, StlVector::first);
        let iterator_proxy = checked_iterator_proxy(e, this, first);
        if proxy == 0 || proxy != iterator_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (position.wrapping_sub(first) as i32 >> 1) as u32
    };
    typed_call!(
        FAMILY,
        0x00b3_4e10,
        short_vector_insert_n(e, this, proxy, position, 1, value)
    );
    let first = e.get(this, StlVector::first);
    let first_proxy = checked_iterator_proxy(e, this, first);
    e.with_stack(8, |e, iterator| {
        let it: Ptr<CheckedIterator> = iterator.cast();
        e.set(it, CheckedIterator::proxy, first_proxy);
        e.set(it, CheckedIterator::position, first);
        typed_call!(
            FAMILY,
            0x00b3_59d0,
            checked_iterator_advance_short(e, it, index)
        );
        let proxy_out = e.get(it, CheckedIterator::proxy);
        let position_out = e.get(it, CheckedIterator::position);
        e.set(out, CheckedIterator::proxy, proxy_out);
        e.set(out, CheckedIterator::position, position_out);
    });
    out
}

// Typed from 00b33af0
/// Erases a range of 16-bit geometry values and returns a checked iterator to the next value.
pub fn short_vector_erase(
    e: &mut Engine,
    this: Ptr<StlVector>,
    out: Ptr<CheckedIterator>,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr<CheckedIterator> {
    erase_range(e, this, out, first, last, EraseKind::ShortElement)
}

// Typed from 00b33bd0
/// Inserts copies of a 16-bit geometry row, growing storage or shifting existing rows.
pub fn short_vectors_insert_n(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: u32,
) {
    insert_vectors(e, InnerKind::Short, this, position, count, value);
}

// Typed from 00b34450
/// Inserts copies of a 32-bit geometry row, growing storage or shifting existing rows.
pub fn word_vectors_insert_n(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: u32,
) {
    insert_vectors(e, InnerKind::Word, this, position, count, value);
}

// Typed from 00b34cd0
/// Resets a 16-bit geometry vector's pointers and buys storage for the requested capacity.
pub fn short_vector_buy(e: &mut Engine, this: Ptr<StlVector>, count: u32) -> bool {
    clear_pointers(e, this);
    if count == 0 {
        return false;
    }
    let limit = SHORT_LIMIT.max(1);
    if limit < count {
        typed_call!(FAMILY, 0x00b0_fb80, throw_vector_too_long(e));
    } else {
        let storage = typed_call!(FAMILY, 0x00b3_5f00, short_allocate(e, count, 0));
        e.set(this, StlVector::first, storage);
        e.set(this, StlVector::last, storage);
        e.set(
            this,
            StlVector::end,
            count.wrapping_mul(2).wrapping_add(storage),
        );
    }
    true
}

// Typed from 00b34d90
/// Releases a 16-bit geometry vector's storage and clears its pointers.
pub fn short_vector_tidy(e: &mut Engine, this: Ptr<StlVector>) {
    let block = e.get(this, StlVector::first);
    if block != 0 {
        e.call(OPERATOR_DELETE, &args![block]);
    }
    clear_pointers(e, this);
}

// Typed from 00b34e10
/// Inserts copies of a 16-bit value, growing storage or shifting the remaining geometry values.
pub fn short_vector_insert_n(
    e: &mut Engine,
    this: Ptr<StlVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: u32,
) {
    let allocator = this.addr().wrapping_add(8);
    let mut capacity = vector_capacity(e, this, 2);
    if count == 0 {
        return;
    }
    let limit = SHORT_LIMIT.max(1);
    if limit.wrapping_sub(vector_len(e, this, 2)) < count {
        typed_call!(FAMILY, 0x00b0_fb80, throw_vector_too_long(e));
        return;
    }
    if capacity < vector_len(e, this, 2).wrapping_add(count) {
        capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = vector_len(e, this, 2).wrapping_add(count);
        if capacity < needed {
            capacity = needed;
        }
        let storage = typed_call!(FAMILY, 0x00b3_5f00, short_allocate(e, capacity, 0));
        let first = e.get(this, StlVector::first);
        let moved = typed_call!(
            FAMILY,
            0x00b3_6ef0,
            short_uninit_copy(e, first, position, storage, allocator)
        );
        typed_call!(FAMILY, 0x00b3_6b80, short_fill_n(e, moved, count, value));
        let filled = moved.wrapping_add(count.wrapping_mul(2));
        let last = e.get(this, StlVector::last);
        typed_call!(
            FAMILY,
            0x00b3_6ef0,
            short_uninit_copy(e, position, last, filled, allocator)
        );
        let new_size = vector_len(e, this, 2).wrapping_add(count);
        let old_first = e.get(this, StlVector::first);
        if old_first != 0 {
            e.call(OPERATOR_DELETE, &args![old_first]);
        }
        e.set(
            this,
            StlVector::end,
            storage.wrapping_add(capacity.wrapping_mul(2)),
        );
        e.set(
            this,
            StlVector::last,
            storage.wrapping_add(new_size.wrapping_mul(2)),
        );
        e.set(this, StlVector::first, storage);
    } else if ((e.get(this, StlVector::last).wrapping_sub(position) as i32 >> 1) as u32) < count {
        let element = e.mem.u16(value);
        let last = e.get(this, StlVector::last);
        typed_call!(
            FAMILY,
            0x00b3_6ef0,
            short_uninit_copy(
                e,
                position,
                last,
                position.wrapping_add(count.wrapping_mul(2)),
                allocator
            )
        );
        e.with_stack(4, |e, slot| {
            e.mem.set_u16(slot.addr(), element);
            let end = e.get(this, StlVector::last);
            let following = (end.wrapping_sub(position) as i32 >> 1) as u32;
            typed_call!(
                FAMILY,
                0x00b3_5580,
                short_uninit_fill_n(e, this, end, count.wrapping_sub(following), slot.addr())
            );
        });
        let new_end = e
            .get(this, StlVector::last)
            .wrapping_add(count.wrapping_mul(2));
        e.set(this, StlVector::last, new_end);
        let stop = e
            .get(this, StlVector::last)
            .wrapping_sub(count.wrapping_mul(2));
        let mut cursor = position;
        while cursor != stop {
            e.mem.set_u16(cursor, element);
            cursor = cursor.wrapping_add(2);
        }
    } else {
        let element = e.mem.u16(value);
        let last = e.get(this, StlVector::last);
        let tail = last.wrapping_sub(count.wrapping_mul(2));
        let end = typed_call!(
            FAMILY,
            0x00b3_6ef0,
            short_uninit_copy(e, tail, last, e.get(this, StlVector::last), allocator)
        );
        e.set(this, StlVector::last, end);
        typed_call!(
            FAMILY,
            0x00b3_5e60,
            short_copy_backward(e, position, tail, last)
        );
        let stop = position.wrapping_add(count.wrapping_mul(2));
        let mut cursor = position;
        while cursor != stop {
            e.mem.set_u16(cursor, element);
            cursor = cursor.wrapping_add(2);
        }
    }
}

// Typed from 00b35580
/// Fills new storage with repeated 16-bit geometry values and returns the end of the fill.
pub fn short_uninit_fill_n(
    e: &mut Engine,
    _this: Ptr<StlVector>,
    destination: u32,
    count: u32,
    value: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00b3_6b80,
        short_fill_n(e, destination, count, value)
    );
    destination.wrapping_add(count.wrapping_mul(2))
}

// Typed from 00b355d0
/// Creates a 32-bit geometry vector by copying another vector's values through checked iterators.
pub fn word_vector_copy_construct(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
) -> Ptr<StlVector> {
    copy_construct_scalar_vector(e, this, other, InnerKind::Word)
}

// Typed from 00b357d0
/// Creates a 16-bit geometry vector by copying another vector's values through checked iterators.
pub fn short_vector_copy_construct(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
) -> Ptr<StlVector> {
    copy_construct_scalar_vector(e, this, other, InnerKind::Short)
}

// Typed from 00b359d0
/// Steps a checked iterator over 16-bit geometry values and validates the resulting position.
pub fn checked_iterator_advance_short(
    e: &mut Engine,
    this: Ptr<CheckedIterator>,
    count: u32,
) -> Ptr<CheckedIterator> {
    if e.get(this, CheckedIterator::proxy) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let container = {
        let proxy = e.get(this, CheckedIterator::proxy);
        if proxy != 0 {
            e.mem.u32(proxy)
        } else {
            0
        }
    };
    let target = e
        .get(this, CheckedIterator::position)
        .wrapping_add(count.wrapping_mul(2));
    if target > e.mem.u32(container.wrapping_add(0x10)) {
        e.call(INVALID_PARAMETER, &args![]);
    } else {
        let container = {
            let proxy = e.get(this, CheckedIterator::proxy);
            if proxy != 0 {
                e.mem.u32(proxy)
            } else {
                0
            }
        };
        if target < e.mem.u32(container.wrapping_add(0x0c)) {
            e.call(INVALID_PARAMETER, &args![]);
        }
    }
    let position = e
        .get(this, CheckedIterator::position)
        .wrapping_add(count.wrapping_mul(2));
    e.set(this, CheckedIterator::position, position);
    this
}

// Typed from 00b35a90
/// Assigns a range of 16-bit geometry rows into existing rows and returns the end of the copy.
pub fn short_vectors_assign_range(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    assign_vectors(e, InnerKind::Short, first, last, dest)
}

// Typed from 00b35b60
/// Assigns a range of 32-bit geometry rows into existing rows and returns the end of the copy.
pub fn word_vectors_assign_range(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    assign_vectors(e, InnerKind::Word, first, last, dest)
}

// Typed from 00b35c30
/// Copies a range of 16-bit geometry values and returns the destination end.
pub fn short_copy(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 1;
    let end = dest.wrapping_add((count as u32).wrapping_mul(2));
    if count > 0 {
        move_bytes(e, dest, first, (count as u32).wrapping_shl(1));
    }
    end
}

// Typed from 00b35ca0
/// Fills new storage with repeated 32-bit geometry values through the allocator overload.
pub fn word_uninit_fill_n_alloc(
    e: &mut Engine,
    first: u32,
    count: u32,
    value: u32,
    _allocator: u32,
) {
    typed_call!(FAMILY, 0x00b3_6b10, word_fill_n(e, first, count, value));
}

// Typed from 00b35ce0
/// Moves 16-bit geometry rows toward the end by swapping rows back to front.
pub fn short_vectors_move_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
) -> u32 {
    swap_vectors_backward(e, InnerKind::Short, first, last, destination_end)
}

// Typed from 00b35da0
/// Moves 32-bit geometry rows toward the end by swapping rows back to front.
pub fn word_vectors_move_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
) -> u32 {
    swap_vectors_backward(e, InnerKind::Word, first, last, destination_end)
}

// Typed from 00b35e60
/// Copies 16-bit geometry values to a destination specified by its end and returns the start.
pub fn short_copy_backward(e: &mut Engine, first: u32, last: u32, destination_end: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 1;
    let start = destination_end.wrapping_sub((count as u32).wrapping_shl(1));
    if count > 0 {
        move_bytes(e, start, first, (count as u32).wrapping_shl(1));
    }
    start
}

// Typed from 00b35f00
/// Allocates storage for 16-bit geometry values through operator new, throwing if the byte size
/// overflows.
pub fn short_allocate(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    allocate_elements(e, count, 2)
}

// Typed from 00b35f60
/// Assigns 16-bit geometry rows through the STL tag-dispatch overload and returns the end of the
/// copy.
pub fn short_vectors_assign_range_tagged(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _tag0: u32,
    _tag1: u32,
    _tag2: u32,
) -> u32 {
    assign_vectors(e, InnerKind::Short, first, last, dest)
}

// Typed from 00b36000
/// Assigns 32-bit geometry rows through the STL tag-dispatch overload and returns the end of the
/// copy.
pub fn word_vectors_assign_range_tagged(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _tag0: u32,
    _tag1: u32,
    _tag2: u32,
) -> u32 {
    assign_vectors(e, InnerKind::Word, first, last, dest)
}

// Typed from 00b360a0
/// Copy-constructs repeated 16-bit geometry rows in newly allocated row storage.
pub fn short_vectors_uninit_fill_n(
    e: &mut Engine,
    dest: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) {
    construct_vector_copies(e, InnerKind::Short, dest, count, value);
}

// Typed from 00b361b0
/// Copy-constructs repeated 32-bit geometry rows in newly allocated row storage.
pub fn word_vectors_uninit_fill_n(
    e: &mut Engine,
    dest: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) {
    construct_vector_copies(e, InnerKind::Word, dest, count, value);
}

// Typed from 00b362c0
/// Copies the 16-bit range named by checked iterators into new storage and returns the destination
/// end.
pub fn short_uninit_copy_checked(
    e: &mut Engine,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 1;
    let end = dest.wrapping_add((count as u32).wrapping_mul(2));
    if count != 0 {
        move_bytes(e, dest, first, (count as u32).wrapping_shl(1));
    }
    end
}

// Typed from 00b36330
/// Assigns 32-bit geometry values from another vector, reusing existing storage when possible.
pub fn word_vector_assign(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
) -> Ptr<StlVector> {
    assign_scalar_vector(e, this, other, InnerKind::Word)
}

// Typed from 00b36600
/// Assigns 16-bit geometry values from another vector, reusing existing storage when possible.
pub fn short_vector_assign(
    e: &mut Engine,
    this: Ptr<StlVector>,
    other: Ptr<StlVector>,
) -> Ptr<StlVector> {
    assign_scalar_vector(e, this, other, InnerKind::Short)
}

// Typed from 00b368d0
/// Copy-constructs a range of 16-bit geometry rows in new storage and returns the end of the copy.
pub fn short_vectors_uninit_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) -> u32 {
    construct_vectors_from(e, InnerKind::Short, first, last, dest)
}

// Typed from 00b369f0
/// Copy-constructs a range of 32-bit geometry rows in new storage and returns the end of the copy.
pub fn word_vectors_uninit_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) -> u32 {
    construct_vectors_from(e, InnerKind::Word, first, last, dest)
}

// Typed from 00b36b10
/// Writes copies of a 32-bit geometry value into consecutive element slots.
pub fn word_fill_n(e: &mut Engine, mut dest: u32, mut count: u32, value: u32) {
    while count != 0 {
        let element = e.mem.u32(value);
        e.mem.set_u32(dest, element);
        count -= 1;
        dest = dest.wrapping_add(4);
    }
}

// Typed from 00b36b80
/// Writes copies of a 16-bit geometry value into consecutive element slots.
pub fn short_fill_n(e: &mut Engine, mut dest: u32, mut count: u32, value: u32) {
    while count != 0 {
        let element = e.mem.u16(value);
        e.mem.set_u16(dest, element);
        count -= 1;
        dest = dest.wrapping_add(2);
    }
}

// Typed from 00b36bf0
/// Moves 16-bit geometry rows to new storage: copy-constructs each target from one empty row, then
/// swaps it with its source.
pub fn short_vectors_uninit_move(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) -> u32 {
    move_construct_vectors(e, InnerKind::Short, first, last, dest)
}

// Typed from 00b36d70
/// Moves 32-bit geometry rows to new storage: copy-constructs each target from one empty row, then
/// swaps it with its source.
pub fn word_vectors_uninit_move(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _allocator: u32,
    _tag0: u32,
    _tag1: u32,
) -> u32 {
    move_construct_vectors(e, InnerKind::Word, first, last, dest)
}

// Typed from 00b36ef0
/// Copies 16-bit geometry values into new storage and returns the destination end.
pub fn short_uninit_copy(e: &mut Engine, first: u32, last: u32, dest: u32, _allocator: u32) -> u32 {
    let count = last.wrapping_sub(first) as i32 >> 1;
    let end = dest.wrapping_add((count as u32).wrapping_mul(2));
    if count != 0 {
        move_bytes(e, dest, first, (count as u32).wrapping_shl(1));
    }
    end
}

// Typed from 00b36f60
/// Exchanges two 32-bit geometry vectors' storage and updates checked iterators' container links.
pub fn word_vector_swap(e: &mut Engine, this: Ptr<StlVector>, other: Ptr<StlVector>) {
    swap_vector_storage(e, this, other);
}

// Typed from 00b37190
/// Exchanges two 16-bit geometry vectors' storage and updates checked iterators' container links.
pub fn short_vector_swap(e: &mut Engine, this: Ptr<StlVector>, other: Ptr<StlVector>) {
    swap_vector_storage(e, this, other);
}

// Typed from 00b373c0
/// Initializes tree wind state with the default strength, leaf rocking enabled, and empty angle
/// data.
pub fn wind_engine_construct(e: &mut Engine, this: Ptr<WindEngine>) -> Ptr<WindEngine> {
    e.set(this, WindEngine::time_frequency_shift, 0);
    let strength = x87_quiet_bits(e.mem.u32(DEFAULT_WIND_STRENGTH));
    e.set(this, WindEngine::wind_strength, strength);
    e.set(this, WindEngine::branch_method, 2);
    e.set(this, WindEngine::frond_method, 2);
    e.set(this, WindEngine::leaf_method, 2);
    e.set(this, WindEngine::rocking_leaves, 1);
    e.set(this, WindEngine::leaf_frequency, 0);
    e.set(this, WindEngine::leaf_throw, 0);
    e.set(this, WindEngine::starting_matrix, 0);
    e.set(this, WindEngine::matrix_span, 4);
    e.set(this, WindEngine::num_leaf_angles, 0);
    e.set(this, WindEngine::rocking_angles, 0);
    e.set(this, WindEngine::rustle_angles, 0);
    e.set(this, WindEngine::speed_wind_scale_0, 1.0);
    e.set(this, WindEngine::speed_wind_scale_1, 1.0);
    e.set(this, WindEngine::leaf_factor_1, 1.0f32.to_bits());
    e.set(this, WindEngine::leaf_factor_0, 1.0f32.to_bits());
    this
}

// Typed from 00b37470
/// Sets tree wind strength, recomputes leaf frequency and throw, and returns the updated time shift.
pub fn wind_engine_set_strength(
    e: &mut Engine,
    this: Ptr<WindEngine>,
    strength: f32,
    second: f32,
    third: f32,
) -> f32 {
    let scale = x87_load32(e.mem.u32(LEAF_FREQUENCY_SCALE));
    let leaf_second = x87_m32(e.get(this, WindEngine::leaf_factor_1));
    let product = x87_mul(x87_mul(scale, x87_m32(second.to_bits())), leaf_second);
    let temporary = x87_store32(product);
    let copied = x87_quiet_bits(strength.to_bits());
    e.set(this, WindEngine::wind_strength, copied);
    let scale = x87_load32(e.mem.u32(LEAF_FREQUENCY_SCALE));
    let frequency = x87_mul(
        x87_mul(scale, x87_m32(e.get(this, WindEngine::wind_strength))),
        x87_m32(e.get(this, WindEngine::leaf_factor_1)),
    );
    e.set(this, WindEngine::leaf_frequency, x87_store32(frequency));
    let scale = x87_load32(e.mem.u32(LEAF_THROW_SCALE));
    let throw = x87_mul(
        x87_mul(scale, x87_m32(e.get(this, WindEngine::wind_strength))),
        x87_m32(e.get(this, WindEngine::leaf_factor_0)),
    );
    e.set(this, WindEngine::leaf_throw, x87_store32(throw));
    let time = x87_load32(e.mem.u32(WIND_TIME));
    let lead = x87_add(x87_mul(time, x87_m32(temporary)), x87_m32(third.to_bits()));
    let time = x87_load32(e.mem.u32(WIND_TIME));
    let trail = x87_mul(time, x87_m32(e.get(this, WindEngine::leaf_frequency)));
    e.set(
        this,
        WindEngine::time_frequency_shift,
        x87_store32(x87_sub(lead, trail)),
    );
    e.set(this, WindEngine::rocking_angles, 0);
    e.set(this, WindEngine::num_leaf_angles, 0);
    f32::from_bits(x87_quiet_bits(
        e.get(this, WindEngine::time_frequency_shift),
    ))
}

// Typed from 00b37510
/// Applies the two leaf factors and wind strength, recomputing leaf frequency and throw.
pub fn wind_engine_set_info(e: &mut Engine, this: Ptr<WindEngine>, info: Ptr<WindInfo>) {
    let first_factor = x87_quiet_bits(e.get(info, WindInfo::leaf_factor_0));
    e.set(this, WindEngine::leaf_factor_0, first_factor);
    let second_factor = x87_quiet_bits(e.get(info, WindInfo::leaf_factor_1));
    e.set(this, WindEngine::leaf_factor_1, second_factor);
    let scale = x87_load32(e.mem.u32(LEAF_FREQUENCY_SCALE));
    let frequency = x87_mul(
        x87_mul(scale, x87_m32(e.get(info, WindInfo::strength))),
        x87_m32(e.get(this, WindEngine::leaf_factor_1)),
    );
    e.set(this, WindEngine::leaf_frequency, x87_store32(frequency));
    let scale = x87_load32(e.mem.u32(LEAF_THROW_SCALE));
    let throw = x87_mul(
        x87_mul(scale, x87_m32(e.get(info, WindInfo::strength))),
        x87_m32(e.get(this, WindEngine::leaf_factor_0)),
    );
    e.set(this, WindEngine::leaf_throw, x87_store32(throw));
    let strength = x87_quiet_bits(e.get(info, WindInfo::strength));
    e.set(this, WindEngine::wind_strength, strength);
}
