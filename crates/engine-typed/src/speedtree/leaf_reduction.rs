//! SpeedTree's leaf LOD reduction and the pair and bit vectors it works on. Coordinates, colors
//! and the reduction thresholds use the x87 control word of the running game thread.
//! ADR-0013 omits the destructor-only frames at `00b40b30`, `00b40c80`, `00b41110`,
//! `00b416d0`, `00b418b0`, `00b419c0` and `00b42030`.

use super::branch::{checked_iterator, vector_at, INVALID_PARAMETER, OPERATOR_DELETE};
use super::{branch, checked_vectors, idv_random, run_00b0eca0, run_00b32410, FAMILY};
use crate::{forms, scene};
use engine_core::abi::OneWord;
use engine_core::abi::{Arg, Words};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// A float copied via the x87 stack.
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    e.mem.set_u32(to, x87_quiet_bits(e.mem.u32(from)));
}

/// Allocates the vector's checked-iterator proxy (`cdecl`, count and hint).
const ALLOCATE_PROXY: u32 = 0x0044_d670;
/// `CIdvRandom::CIdvRandom` (`00b3f100`), `GetUniform` (`00b3f130`: low, high; the result in `ST0`),
/// the function-local static generator of `00b40c80` (`011f8f04`) and its guard word
/// (`011f8f08`), and `_atexit` (`00ec658f`) with the destructor the static registers
/// (`00fdc740`).
const RANDOM_STATIC: u32 = 0x011f_8f04;
const RANDOM_GUARD: u32 = 0x011f_8f08;
const ATEXIT: u32 = 0x00ec_658f;
const RANDOM_DESTRUCTOR: u32 = 0x00fd_c740;
/// Constants the code reads: the floats `[0107d9a0]`, `[01016410]` (100.0) and `[0101b268]` of the
/// tree-info constructor, `[01016248]` (0.5), `[01016970]` (the largest float; the nearest-leaf
/// search starts from it) and the double `[01011588]` of `00b40c80`.
const TREE_FAR_DEFAULT: u32 = 0x0107_d9a0;
const TREE_NEAR_DEFAULT: u32 = 0x0101_6410;
const TREE_SIZE_DEFAULT: u32 = 0x0101_b268;
const HALF_FLOAT: u32 = 0x0101_6248;
const LARGEST_FLOAT: u32 = 0x0101_6970;
const SIZE_SCALE_DOUBLE: u32 = 0x0101_1588;

/// The six words of a leaf pointer vector passed by value.
#[derive(Clone, Copy)]
pub struct LeafVectorWords(pub [u32; 6]);

impl Arg for LeafVectorWords {
    const WORDS: usize = 6;

    fn take(words: &[u32], cursor: &mut usize) -> Self {
        Self(core::array::from_fn(|_| u32::take(words, cursor)))
    }

    fn put(self, words: &mut Vec<u32>) {
        words.extend_from_slice(&self.0);
    }

    fn put_words(self, words: &mut Words) {
        words.extend_from_slice(&self.0);
    }
}

fn leaf_vector_words(e: &Engine, area: Ptr) -> LeafVectorWords {
    LeafVectorWords([0, 4, 8, 12, 16, 20].map(|offset| e.mem.u32(area.addr() + offset)))
}

// Typed from 00b40a60
/// `SIdvTreeInfo::SIdvTreeInfo` (Xbox PDB layout; `thiscall`, `this` only): makes the texture
/// file name string empty (`0044a730`, `(0, 0)`) and sets `m_fFar` to the float at `[0107d9a0]`,
/// `m_fNear` to the float at `[01016410]`, `m_nSeed` to 1200, `m_fSize` to the float at
/// `[0101b268]`, `m_fSizeVariance` to 0 and `m_nFlareSeed` to 444. Returns `this`.
pub fn construct_tree_info(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, t, false, 0u32)
    );
    copy_float(e, t + 0x1C, TREE_FAR_DEFAULT);
    copy_float(e, t + 0x20, TREE_NEAR_DEFAULT);
    e.mem.set_u32(t + 0x24, 1200);
    copy_float(e, t + 0x28, TREE_SIZE_DEFAULT);
    e.mem.set_u32(t + 0x2c, 0);
    e.mem.set_u32(t + 0x30, 444);
    this
}

// Typed from 00b40ad0
/// `CLeafLodEngine::CLeafLodEngine(const SIdvLeafInfo *, float, float, float)` (Xbox PDB layout;
/// `thiscall`, four arguments, `RET 0x10`): constructs the pair vector (`00b416d0`), then stores
/// the spacing tolerance (the first float, `+0x18`), the reduction percentage (the second,
/// `+0x1C`), the leaf info pointer (`+0x20`) and the size increase factor (the third, `+0x24`);
/// the floats go through the x87 stack. Returns `this`.
pub fn construct_leaf_reducer(
    e: &mut Engine,
    this: Ptr,
    leaf_info: Ptr,
    spacing_tolerance: f32,
    reduction_percentage: f32,
    size_increase_factor: f32,
) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x00b4_16d0, construct_pair_vector(e, this));
    e.mem
        .set_u32(t + 0x18, x87_quiet_bits(spacing_tolerance.to_bits()));
    e.mem
        .set_u32(t + 0x1C, x87_quiet_bits(reduction_percentage.to_bits()));
    e.mem.set_u32(t + 0x20, leaf_info.addr());
    e.mem
        .set_u32(t + 0x24, x87_quiet_bits(size_increase_factor.to_bits()));
    this
}

// Typed from 00b40b30
/// `CLeafLodEngine::Compute` (`thiscall`, `RET 0x1C`: the
/// pointer to the returned `std::vector<CBillboardLeaf *>` and the vector of the leaves passed
/// by value, six words): makes a local leaf vector (`00b17db0`), copy constructs the argument
/// (`00b355d0`) in place in the argument area of `00b41110` (`00b40b78`..`00b40b84`: its proxy
/// names that area) for `00b41110` (which consumes it) to pair up close leaves, runs `00b40c80`
/// to merge the pairs into new leaves and assigns its result to the local vector
/// (`00b36330`); the temporary result is tidied (`00b17f50`) and its proxy deleted; the local
/// vector is copied into the returned vector (`00b355d0`) and tidied and deleted too, as is
/// the by-value argument. Returns the returned vector.
pub fn compute_leaf_reduction(
    e: &mut Engine,
    this: Ptr,
    returned: Ptr,
    leaves: LeafVectorWords,
) -> Ptr {
    e.with_stack(0x18, |e, argument| {
        let arg = argument.addr();
        for (i, word) in (0u32..).zip(leaves.0.iter()) {
            e.mem.set_u32(arg + 4 * i, *word);
        }
        e.with_stack(0x18, |e, local| {
            let local = local.addr();
            typed_call!(
                FAMILY,
                0x00b1_7db0,
                super::branch_sort::construct_word_vector(e, Ptr::new(local))
            );
            // 00b40b78: `SUB ESP,0x18; MOV ECX,ESP`: the copy is built in the outgoing argument
            // area, which stays in place as `00b41110`'s own `[EBP+8]` (its `RET 0x18` frees it).
            e.with_stack(0x18, |e, outgoing| {
                typed_call!(
                    FAMILY,
                    0x00b3_55d0,
                    run_00b32410::word_vector_copy_construct(e, outgoing.cast(), argument.cast())
                ); // 00b40b84
                typed_call!(
                    FAMILY,
                    0x00b4_1110,
                    find_leaf_pairs(e, this, leaf_vector_words(e, outgoing))
                ); // 00b40b95: the area itself, not a copy
            });
            e.with_stack(0x18, |e, result| {
                let result = result.addr();
                let produced = typed_call!(
                    FAMILY,
                    0x00b4_0c80,
                    merge_leaf_pairs(e, this, Ptr::new(result))
                )
                .addr();
                typed_call!(
                    FAMILY,
                    0x00b3_6330,
                    run_00b32410::word_vector_assign(e, Ptr::new(local), Ptr::new(produced))
                );
                typed_call!(
                    FAMILY,
                    0x00b1_7f50,
                    super::branch_sort::tidy_words(e, Ptr::new(result))
                );
                let proxy = e.mem.u32(result);
                e.call(OPERATOR_DELETE, &args![proxy]);
            });
            typed_call!(
                FAMILY,
                0x00b3_55d0,
                run_00b32410::word_vector_copy_construct(e, returned.cast(), Ptr::new(local))
            );
            typed_call!(
                FAMILY,
                0x00b1_7f50,
                super::branch_sort::tidy_words(e, Ptr::new(local))
            );
            let proxy = e.mem.u32(local);
            e.call(OPERATOR_DELETE, &args![proxy]);
        });
        typed_call!(
            FAMILY,
            0x00b1_7f50,
            super::branch_sort::tidy_words(e, Ptr::new(arg))
        );
        let proxy = e.mem.u32(arg);
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
    returned
}

// Typed from 00b40c80
/// Builds the reduced leaf vector through the caller’s result slot. The texture index selects a
/// 0x54-byte leaf texture record.
pub fn merge_leaf_pairs(e: &mut Engine, this: Ptr, returned: Ptr) -> Ptr {
    let t = this.addr();
    if e.mem.u32(RANDOM_GUARD) & 1 == 0 {
        e.mem.set_u32(RANDOM_GUARD, e.mem.u32(RANDOM_GUARD) | 1);
        typed_call!(
            FAMILY,
            0x00b3_f100,
            idv_random::cidv_random_constructor(e, Ptr::new(RANDOM_STATIC))
        );
        e.call(ATEXIT, &args![RANDOM_DESTRUCTOR]);
    }
    e.with_stack(0x18 + 8 + 8 + 8, |e, frame| {
        let local = frame.addr();
        let it_a = local + 0x18;
        let it_b = it_a + 8;
        let new_leaf_slot = it_b + 8;
        typed_call!(
            FAMILY,
            0x00b1_7db0,
            super::branch_sort::construct_word_vector(e, Ptr::new(local))
        );
        let first = e.mem.u32(t + 0x0C);
        typed_call!(
            FAMILY,
            0x00b4_2980,
            super::frondengine::construct_guide_iterator(
                e,
                Ptr::new(OneWord::one_word(it_a)),
                first,
                this.cast()
            )
        );
        loop {
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b4_2980,
                super::frondengine::construct_guide_iterator(
                    e,
                    Ptr::new(OneWord::one_word(it_b)),
                    last,
                    this.cast()
                )
            );
            if typed_call!(
                FAMILY,
                0x00b2_ac30,
                super::tree_setup::iterators_equal(
                    e,
                    Ptr::new(OneWord::one_word(it_a)),
                    Ptr::new(OneWord::one_word(it_b))
                )
            ) {
                break;
            }
            let random = f64::from(typed_call!(
                FAMILY,
                0x00b3_f130,
                idv_random::cidv_random_get_uniform(e, Ptr::new(RANDOM_STATIC), 0.0, 1.0)
            ));
            if x87_load32(e.mem.u32(t + 0x1C)) < random {
                merge_pair(e, this, it_a, new_leaf_slot, local);
            }
            typed_call!(
                FAMILY,
                0x00b4_1d40,
                increment_pair_iterator(e, Ptr::new(it_a))
            ); // 00b40d2c: one 8-byte pair on
        }
        typed_call!(
            FAMILY,
            0x00b3_55d0,
            run_00b32410::word_vector_copy_construct(e, returned.cast(), Ptr::new(local))
        );
        typed_call!(
            FAMILY,
            0x00b1_7f50,
            super::branch_sort::tidy_words(e, Ptr::new(local))
        );
        let proxy = e.mem.u32(local);
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
    returned
}

/// The body of `00b40c80`'s loop for the pair at the iterator `it`: builds the merged leaf in
/// the slot `leaf_slot` and appends it to the vector at `result`.
fn merge_pair(e: &mut Engine, this: Ptr, it: u32, leaf_slot: u32, result: u32) {
    let t = this.addr();
    let entry = typed_call!(
        FAMILY,
        0x00b2_ab50,
        super::tree_setup::iterator_deref(e, Ptr::new(it))
    );
    let leaf = e.mem.u32(entry);
    let new_leaf = typed_call!(
        FAMILY,
        0x00b4_03a0,
        super::billboardleaf::clone_leaf(e, Ptr::new(leaf))
    )
    .addr();
    e.mem.set_u32(leaf_slot, new_leaf);
    let entry = typed_call!(
        FAMILY,
        0x00b2_ab50,
        super::tree_setup::iterator_deref(e, Ptr::new(it))
    );
    let match_position = e.mem.u32(entry + 4).wrapping_add(4);
    let entry = typed_call!(
        FAMILY,
        0x00b2_ab50,
        super::tree_setup::iterator_deref(e, Ptr::new(it))
    );
    let leaf_position = e.mem.u32(entry).wrapping_add(4);
    // `half * (a + b)` per axis, each sum and product stored as a float.
    let mut middle = [0u32; 3];
    for (axis, slot) in (0u32..).zip(&mut middle) {
        let offset = 4 * axis;
        let sum = x87_store32(x87_add(
            x87_load32(e.mem.u32(match_position + offset)),
            x87_m32(e.mem.u32(leaf_position + offset)),
        ));
        let sum = x87_quiet_bits(sum);
        let half = x87_load32(e.mem.u32(HALF_FLOAT));
        *slot = x87_store32(x87_mul(half, x87_m32(sum)));
    }
    let middle = middle.map(x87_quiet_bits);
    let entry = typed_call!(
        FAMILY,
        0x00b2_ab50,
        super::tree_setup::iterator_deref(e, Ptr::new(it))
    );
    let texture = u32::from(e.mem.u8(e.mem.u32(entry) + 0x40));
    let index = texture / 2;
    let info = e.mem.u32(t + 0x20);
    let texture_at = vector_at(e, info + 0x10, index, 0x54);
    let scale: f64 = e.global(SIZE_SCALE_DOUBLE);
    let origin = x87_sub(x87_load32(e.mem.u32(texture_at + 0x34)), scale);
    let factor = x87_mul(
        x87_mul(
            x87_load32(e.mem.u32(t + 0x24)),
            x87_m32(e.mem.u32(texture_at + 0x4C)),
        ),
        scale,
    );
    let lift = x87_store32(x87_mul(origin, factor));
    let lifted = x87_store32(x87_add(x87_load32(middle[2]), x87_m32(lift)));
    e.mem.set_u32(new_leaf + 4, middle[0]);
    e.mem.set_u32(new_leaf + 8, middle[1]);
    e.mem.set_u32(new_leaf + 12, lifted);
    let first_entry = typed_call!(
        FAMILY,
        0x00b2_ab50,
        super::tree_setup::iterator_deref(e, Ptr::new(it))
    );
    let second_entry = typed_call!(
        FAMILY,
        0x00b2_ab50,
        super::tree_setup::iterator_deref(e, Ptr::new(it))
    );
    let colors = e.with_stack(0x18, |e, slots| {
        let first_slot = slots.addr();
        let second_slot = first_slot + 0xC;
        let match_leaf = e.mem.u32(first_entry + 4);
        let first_color = typed_call!(
            FAMILY,
            0x00b4_0430,
            super::billboardleaf::get_color(e, Ptr::new(match_leaf), Ptr::new(first_slot))
        )
        .addr();
        let leaf = e.mem.u32(second_entry);
        let second_color = typed_call!(
            FAMILY,
            0x00b4_0430,
            super::billboardleaf::get_color(
                e,
                Ptr::new(leaf),
                Ptr::new(OneWord::one_word(second_slot))
            )
        )
        .addr();
        let mut sums = [0u32; 3];
        for (axis, slot) in (0u32..).zip(&mut sums) {
            let offset = 4 * axis;
            *slot = x87_store32(x87_add(
                x87_load32(e.mem.u32(first_color + offset)),
                x87_m32(e.mem.u32(second_color + offset)),
            ));
        }
        sums
    });
    let mut halves = [0u32; 3];
    for (axis, slot) in halves.iter_mut().enumerate() {
        let sum = x87_quiet_bits(colors[axis]);
        let half = x87_load32(e.mem.u32(HALF_FLOAT));
        *slot = x87_quiet_bits(x87_store32(x87_mul(half, x87_m32(sum))));
    }
    e.with_stack(0xC, |e, color| {
        for (axis, word) in (0u32..).zip(halves.iter()) {
            e.mem.set_u32(color.addr() + 4 * axis, *word);
        }
        typed_call!(
            FAMILY,
            0x00b4_04c0,
            super::billboardleaf::set_color(
                e,
                Ptr::new(OneWord::one_word(new_leaf)),
                Ptr::new(OneWord::one_word(color)),
                0u8
            )
        );
    });
    typed_call!(
        FAMILY,
        0x00b1_5390,
        branch::push_int(e, Ptr::new(result), Ptr::new(leaf_slot))
    );
}

// Typed from 00b41110
/// Finds the nearest unused leaf for each candidate. The input vector header occupies six
/// argument words, and its incoming storage is consumed.
pub fn find_leaf_pairs(e: &mut Engine, this: Ptr, leaves: LeafVectorWords) {
    // When the caller built the vector in its argument area, its proxy names that area.
    let proxy = leaves.0[0];
    if proxy != 0 && e.mem.is_mapped(proxy) {
        let area = Ptr::new(e.mem.u32(proxy));
        if !area.is_null()
            && e.mem.is_mapped(area.addr())
            && leaf_vector_words(e, area).0 == leaves.0
        {
            pair_leaves_in_place(e, this, area);
            return;
        }
    }
    e.with_stack(0x18, |e, area| {
        for (i, word) in (0u32..).zip(leaves.0) {
            e.mem.set_u32(area.addr() + 4 * i, word);
        }
        pair_leaves_in_place(e, this, area);
    });
}

fn pair_leaves_in_place(e: &mut Engine, this: Ptr, vector: Ptr) {
    let t = this.addr();
    {
        let v = vector.addr(); // 00b41145: the vector is `[EBP+8]` itself, worked on in place
        let count = (e.mem.u32(v + 0x10).wrapping_sub(e.mem.u32(v + 0x0C)) as i32 >> 2) as u32;
        e.with_stack(0x24 + 0x60, |e, frame| {
            let bits = frame.addr();
            // Scratch objects: iterators and references of three words, the pair, two vector
            // iterators of two words, the flag and the bit-vector helpers' temporaries.
            let advanced = bits + 0x24;
            let fresh = advanced + 0xC;
            let second = fresh + 0xC;
            let reference = second + 0xC;
            let pair = reference + 0xC;
            let it_a = pair + 8;
            let it_b = it_a + 8;
            let it_end = it_b + 8;
            let flag = it_end + 8;
            typed_call!(
                FAMILY,
                0x00b4_18b0,
                construct_bit_vector(e, Ptr::new(bits), count, 0)
            );
            e.mem.set_u8(flag, 0);
            typed_call!(
                FAMILY,
                0x00b4_1a50,
                bit_begin(e, Ptr::new(bits), Ptr::new(advanced))
            );
            let size = e.mem.u32(bits + 8);
            if size != 0 {
                typed_call!(
                    FAMILY,
                    0x00b4_2a60,
                    checked_vectors::advance_bit_iterator(e, Ptr::new(advanced), size as i32)
                );
            }
            let end_words = [
                e.mem.u32(advanced),
                e.mem.u32(advanced + 4),
                e.mem.u32(advanced + 8),
            ];
            let first_iterator = typed_call!(
                FAMILY,
                0x00b4_1a50,
                bit_begin(e, Ptr::new(bits), Ptr::new(fresh))
            )
            .addr();
            let begin_words = [
                e.mem.u32(first_iterator),
                e.mem.u32(first_iterator + 4),
                e.mem.u32(first_iterator + 8),
            ];
            typed_call!(
                FAMILY,
                0x00b4_2ed0,
                checked_vectors::fill_bits(
                    e,
                    begin_words[0],
                    begin_words[1],
                    begin_words[2],
                    end_words[0],
                    end_words[1],
                    end_words[2],
                    Ptr::new(flag)
                )
            );
            let first = e.mem.u32(v + 0x0C);
            typed_call!(
                FAMILY,
                0x00b4_2980,
                super::frondengine::construct_guide_iterator(
                    e,
                    Ptr::new(OneWord::one_word(it_a)),
                    first,
                    Ptr::new(v)
                )
            );
            loop {
                let last = e.mem.u32(v + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b4_2980,
                    super::frondengine::construct_guide_iterator(
                        e,
                        Ptr::new(OneWord::one_word(it_end)),
                        last,
                        Ptr::new(v)
                    )
                );
                if typed_call!(
                    FAMILY,
                    0x00b2_ac30,
                    super::tree_setup::iterators_equal(
                        e,
                        Ptr::new(OneWord::one_word(it_a)),
                        Ptr::new(OneWord::one_word(it_end))
                    )
                ) {
                    break;
                }
                let entry = typed_call!(
                    FAMILY,
                    0x00b2_ab50,
                    super::tree_setup::iterator_deref(e, Ptr::new(OneWord::one_word(it_a)))
                );
                let leaf_a = e.mem.u32(entry);
                e.mem.set_u32(pair, leaf_a);
                e.mem.set_u32(pair + 4, 0);
                let mut best = x87_quiet_bits(e.mem.u32(LARGEST_FLOAT));
                let mut best_index = -1i32;
                let first = e.mem.u32(v + 0x0C);
                typed_call!(
                    FAMILY,
                    0x00b4_2980,
                    super::frondengine::construct_guide_iterator(
                        e,
                        Ptr::new(OneWord::one_word(second)),
                        first,
                        Ptr::new(v)
                    )
                );
                let mut index = typed_call!(
                    FAMILY,
                    0x00b4_20a0,
                    word_distance(e, Ptr::new(it_a), Ptr::new(second))
                )
                .wrapping_add(1);
                // The second iterator starts one past the first.
                let (proxy, position) = (e.mem.u32(it_a), e.mem.u32(it_a + 4));
                e.mem.set_u32(it_b, proxy);
                e.mem.set_u32(it_b + 4, position);
                typed_call!(
                    FAMILY,
                    0x00b2_e330,
                    super::geometry_storage::advance_words(
                        e,
                        Ptr::new(OneWord::one_word(it_b)),
                        1u32
                    )
                );
                loop {
                    let last = e.mem.u32(v + 0x10);
                    typed_call!(
                        FAMILY,
                        0x00b4_2980,
                        super::frondengine::construct_guide_iterator(
                            e,
                            Ptr::new(OneWord::one_word(it_end)),
                            last,
                            Ptr::new(v)
                        )
                    );
                    if typed_call!(
                        FAMILY,
                        0x00b2_ac30,
                        super::tree_setup::iterators_equal(
                            e,
                            Ptr::new(OneWord::one_word(it_b)),
                            Ptr::new(OneWord::one_word(it_end))
                        )
                    ) {
                        break;
                    }
                    // The bit of the candidate: stops the search when set.
                    if bit_at(e, bits, advanced, reference, index as u32) {
                        break;
                    }
                    // The preceding read stops the loop if this unchanged bit is set.
                    if !bit_at(e, bits, advanced, reference, index as u32) {
                        let candidate = typed_call!(
                            FAMILY,
                            0x00b2_ab50,
                            super::tree_setup::iterator_deref(e, Ptr::new(OneWord::one_word(it_b)))
                        );
                        let candidate_position = e.mem.u32(candidate).wrapping_add(4);
                        let entry = typed_call!(
                            FAMILY,
                            0x00b2_ab50,
                            super::tree_setup::iterator_deref(e, Ptr::new(OneWord::one_word(it_a)))
                        );
                        let leaf_position = e.mem.u32(entry).wrapping_add(4);
                        let distance = typed_call!(
                            scene::FAMILY,
                            0x00b0_4d40,
                            scene::speedtree::distance(
                                e,
                                Ptr::new(leaf_position),
                                Ptr::new(candidate_position)
                            )
                        );
                        let distance = distance.to_bits();
                        let tolerance = x87_load32(e.mem.u32(t + 0x18));
                        if x87_load32(distance) < tolerance
                            && x87_load32(distance) < x87_load32(best)
                        {
                            best = x87_quiet_bits(distance);
                            let candidate = typed_call!(
                                FAMILY,
                                0x00b2_ab50,
                                super::tree_setup::iterator_deref(
                                    e,
                                    Ptr::new(OneWord::one_word(it_b))
                                )
                            );
                            let matched = e.mem.u32(candidate);
                            e.mem.set_u32(pair + 4, matched);
                            best_index = index;
                        }
                    }
                    index = index.wrapping_add(1);
                    typed_call!(
                        FAMILY,
                        0x00b2_abc0,
                        super::tree_setup::iterator_next(e, Ptr::new(OneWord::one_word(it_b)))
                    );
                }
                if e.mem.u32(pair + 4) != 0 {
                    set_bit_at(e, bits, advanced, reference, best_index as u32);
                    typed_call!(FAMILY, 0x00b4_17b0, push_leaf_pair(e, this, Ptr::new(pair)));
                }
                typed_call!(
                    FAMILY,
                    0x00b2_abc0,
                    super::tree_setup::iterator_next(e, Ptr::new(OneWord::one_word(it_a)))
                );
            }
            typed_call!(FAMILY, 0x00b4_19c0, destroy_bit_vector(e, Ptr::new(bits)));
        });
        typed_call!(
            FAMILY,
            0x00b1_7f50,
            super::branch_sort::tidy_words(e, Ptr::new(v))
        );
        let proxy = e.mem.u32(v);
        e.call(OPERATOR_DELETE, &args![proxy]);
    } // 00b416c9: `RET 0x18`, the argument area goes with the caller's frame
}

/// Makes the bit reference of bit `index` of the bit vector at `bits` the way `00b41110` does:
/// the begin iterator (`00b41a50`) is copied, advanced by `index` (`00b42a60`) and given to the
/// reference constructor (`00b42be0`). `iterator` and `reference` are scratch objects of three
/// words; returns the reference's bit offset word.
fn bit_reference(e: &mut Engine, bits: u32, iterator: u32, reference: u32, index: u32) -> u32 {
    let begin = typed_call!(
        FAMILY,
        0x00b4_1a50,
        bit_begin(e, Ptr::new(bits), Ptr::new(iterator))
    )
    .addr();
    let words = [e.mem.u32(begin), e.mem.u32(begin + 4), e.mem.u32(begin + 8)];
    for (i, word) in (0u32..).zip(words.iter()) {
        e.mem.set_u32(iterator + 4 * i, *word);
    }
    typed_call!(
        FAMILY,
        0x00b4_2a60,
        checked_vectors::advance_bit_iterator(e, Ptr::new(iterator), index as i32)
    );
    typed_call!(
        FAMILY,
        0x00b4_2be0,
        checked_vectors::copy_bit_iterator(e, Ptr::new(reference), Ptr::new(iterator))
    );
    e.mem.u32(reference + 8)
}

/// Whether bit `index` is set, as `00b41110` tests it: `1 << (offset & 31)` against the word
/// the reference gives (`00b420f0`).
fn bit_at(e: &mut Engine, bits: u32, iterator: u32, reference: u32, index: u32) -> bool {
    let offset = bit_reference(e, bits, iterator, reference, index);
    let mask = 1u32 << (offset & 31);
    let word = typed_call!(FAMILY, 0x00b4_20f0, bit_word(e, Ptr::new(reference)));
    e.mem.u32(word) & mask != 0
}

/// Sets bit `index` (`00b41ae0` with `true` on its reference).
fn set_bit_at(e: &mut Engine, bits: u32, iterator: u32, reference: u32, index: u32) {
    bit_reference(e, bits, iterator, reference, index);
    typed_call!(FAMILY, 0x00b4_1ae0, assign_bit(e, Ptr::new(reference), 1));
}

// Typed from 00b416d0
/// Default-constructs the pair vector (`std::vector<SLodEntry>`, `thiscall`, `this` only).
/// Allocates the 8-byte proxy (`0044d670(1, 0)`) and stores `this` in it when allocated.
/// Stores the proxy (or zero) in the vector's first word and buys room for no elements
/// (`00b41c80`). Returns `this`.
pub fn construct_pair_vector(e: &mut Engine, this: Ptr) -> Ptr {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    let stored = if proxy == 0 {
        0
    } else {
        e.mem.set_u32(proxy, this.addr());
        proxy
    };
    e.mem.set_u32(this.addr(), stored);
    typed_call!(FAMILY, 0x00b4_1c80, allocate_pair_storage(e, this, 0));
    this
}

// Typed from 00b417b0
/// `push_back` of the pair vector (`thiscall`, one argument,
/// `RET 4`): with spare capacity (the sizes in 8-byte elements, shifted arithmetically) the
/// element at `value` is constructed at the end (`00b42f40`) and the end advanced by 8.
/// The call takes two unused bytes. The exe zeroes one and leaves the other uninitialised.
/// With no spare room, it uses the checked insert `00b41b50` at the end.
pub fn push_leaf_pair(e: &mut Engine, this: Ptr, value: Ptr) {
    let base = this.addr();
    let size = (e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0x0C)) as i32 >> 3) as u32;
    let capacity = entry_capacity(e, base);
    if size < capacity {
        let last = e.mem.u32(base + 0x10);
        typed_call!(
            FAMILY,
            0x00b4_2f40,
            checked_vectors::fill_pairs(e, last, 1, value, base + 8, 0, 0)
        );
        e.mem.set_u32(base + 0x10, 8u32.wrapping_add(last));
    } else {
        let last = e.mem.u32(base + 0x10);
        let proxy = checked_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b4_1b50,
                insert_leaf_pair(e, this, out, proxy, last, value)
            );
        });
    }
}

/// The capacity of the 8-byte-element vector at `vector`: zero without storage, else
/// `(end - first) >> 3` (arithmetic shift).
fn entry_capacity(e: &Engine, vector: u32) -> u32 {
    if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        (e.mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
            >> 3) as u32
    }
}

// Typed from 00b418b0
/// `std::vector<bool>::vector(size_type n, bool value)` (`thiscall`, `RET 8`, byte value):
/// allocates the container proxy
/// (`0044abd0` on `this + 4`, argument 1), stores `this` in its first word when it was allocated
/// and the proxy (or zero) in the vector's first word, clears the bit count (`+8`), builds the
/// bit words (`+0x0C`, `(n + 31) >> 5` words, all ones for `true`; `00b42030`) and sets the size
/// (`00b41db0`). Returns `this`.
pub fn construct_bit_vector(e: &mut Engine, this: Ptr, n: u32, value: u8) -> Ptr {
    let t = this.addr();
    let proxy = typed_call!(
        forms::FAMILY,
        0x0044_abd0,
        forms::word_vector::word_allocator_allocate(e, t + 4, 1u32)
    );
    let stored = if proxy == 0 {
        0
    } else {
        e.mem.set_u32(proxy, t);
        proxy
    };
    e.mem.set_u32(t, stored);
    e.mem.set_u32(t + 8, 0);
    // `NEG` of the byte and `SBB`: all ones when the value is not zero.
    let fill = if value != 0 { u32::MAX } else { 0 };
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), fill);
        typed_call!(
            FAMILY,
            0x00b4_2030,
            construct_bit_words(e, Ptr::new(t + 0x0c), n.wrapping_add(31) >> 5, word.addr())
        );
    });
    typed_call!(FAMILY, 0x00b4_1db0, set_bit_count(e, this, n));
    this
}

// Typed from 00b419c0
/// The destructor of the bit vector (`thiscall`, `this` only): clears the bit count (`+8`),
/// tidies the bit words (`00b17f50` on `this + 0xC`), deletes their proxy (the word at `+0xC`) and
/// then the container proxy (the word at `+0`).
pub fn destroy_bit_vector(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t + 8, 0);
    typed_call!(
        FAMILY,
        0x00b1_7f50,
        super::branch_sort::tidy_words(e, Ptr::new(t + 0x0C))
    );
    let words_proxy = e.mem.u32(t + 0x0C);
    e.call(OPERATOR_DELETE, &args![words_proxy]);
    let proxy = e.mem.u32(t);
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b41a50
/// `std::vector<bool>::begin` (`thiscall`, one argument,
/// `RET 4`: where to write the iterator): the iterator at the first bit word (`+0x18`, the word
/// vector's `_Myfirst`, with the range checks of the checked iterator on the vector at `+0xC`)
/// is built, and `out` is set to (the container proxy, the first word's address, bit 0); a
/// null `this` takes the invalid-parameter path (`00ec7c56`). Returns `out`.
pub fn bit_begin(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let t = this.addr();
    let words = t.wrapping_add(0x0C);
    let first = e.mem.u32(words + 0x0C);
    checked_iterator(e, words, first);
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, first);
    e.mem.set_u32(out.addr() + 8, 0);
    if t == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(t);
    e.mem.set_u32(out.addr(), proxy);
    out
}

// Typed from 00b41ae0
/// `std::vector<bool>::reference::operator=(bool)` (`thiscall`,
/// one argument, `RET 4`; `this` is the reference: a proxy, a word address and a bit offset
/// at `+8`): sets the bit (`1 << (offset & 31)`, ORed into the word that `00b420f0` finds) for
/// a nonzero value, else clears it. Returns `this`.
pub fn assign_bit(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    let word = typed_call!(FAMILY, 0x00b4_20f0, bit_word(e, this));
    let mask = 1u32 << (e.mem.u32(this.addr() + 8) & 31);
    let current = e.mem.u32(word);
    if value != 0 {
        e.mem.set_u32(word, mask | current);
    } else {
        e.mem.set_u32(word, !mask & current);
    }
    this
}

// Typed from 00b41b50
/// Inserts one pair before an iterator (`thiscall`, `RET 0x10`): takes the result slot, the
/// iterator's proxy and position, and the pair to insert. With elements present, the first iterator
/// is checked and the position must belong to this vector (its proxy nonzero and equal to the
/// vector's); the offset of the position in 8-byte elements is kept (0 for an empty vector).
/// `00b42180` inserts one copy; then the iterator at the new first element is advanced by the
/// offset (`00b42ce0`) and written to `out` (proxy, position). Returns `out`.
pub fn insert_leaf_pair(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    let t = this.addr();
    let offset = if (e.mem.u32(t + 0x10).wrapping_sub(e.mem.u32(t + 0x0C)) as i32 >> 3) == 0 {
        0
    } else {
        let first = e.mem.u32(t + 0x0C);
        let first_proxy = checked_iterator(e, t, first);
        if proxy == 0 || proxy != first_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (position.wrapping_sub(first) as i32 >> 3) as u32
    };
    typed_call!(
        FAMILY,
        0x00b4_2180,
        insert_leaf_pairs(e, this, proxy, position, 1, value)
    );
    let first = e.mem.u32(t + 0x0C);
    let first_proxy = checked_iterator(e, t, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), first_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        typed_call!(
            FAMILY,
            0x00b4_2ce0,
            checked_vectors::advance_pair_iterator(e, iterator, offset)
        );
        let (proxy_out, position_out) =
            (e.mem.u32(iterator.addr()), e.mem.u32(iterator.addr() + 4));
        e.mem.set_u32(out.addr(), proxy_out);
        e.mem.set_u32(out.addr() + 4, position_out);
    });
    out
}

// Typed from 00b41c80
/// `_Buy(count)` of the pair vector (`thiscall`, one argument,
/// `RET 4`; the result in `AL`): clears the first, last and end pointers; a count of zero
/// buys nothing (false); above `0x1FFFFFFF` raises the length error (`00b0fb80`); otherwise
/// allocates (`00b42df0`) room for `count` 8-byte pairs, sets last to first and end past the
/// room. True when it did not buy zero.
pub fn allocate_pair_storage(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let t = this.addr();
    e.mem.set_u32(t + 0x0C, 0);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u32(t + 0x14, 0);
    if count == 0 {
        return false;
    }
    if count > 0x1fff_ffff {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
    } else {
        let storage = typed_call!(
            FAMILY,
            0x00b4_2df0,
            checked_vectors::allocate_pairs(e, count, 0u32)
        );
        e.mem.set_u32(t + 0x0C, storage);
        let first = e.mem.u32(t + 0x0C);
        e.mem.set_u32(t + 0x10, first);
        e.mem.set_u32(
            t + 0x14,
            e.mem.u32(t + 0x0C).wrapping_add(count.wrapping_mul(8)),
        );
    }
    true
}

// Typed from 00b41d40
/// The checked increment of a pair-vector iterator (`fastcall`,
/// `this` only; the iterator is a proxy and a position): the proxy must be nonzero (else the
/// invalid-parameter path, `00ec7c56`) and the position must be below the owner vector's last
/// pointer (the owner is the word the proxy points to); then it advances by 8. Returns `this`.
pub fn increment_pair_iterator(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    if e.mem.u32(t) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let owner = if e.mem.u32(t) == 0 {
        0
    } else {
        e.mem.u32(e.mem.u32(t))
    };
    if e.mem.u32(t + 4) >= e.mem.u32(owner + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let next = e.mem.u32(t + 4).wrapping_add(8);
    e.mem.set_u32(t + 4, next);
    this
}

// Typed from 00b41db0
/// Sets the bit-vector size and trims unused bits (`thiscall`, `RET 4`). The largest size
/// is `0x3FFFFFFF` words of 32 bits
/// (`>= 0x7FFFFFF` makes it `0xFFFFFFFF`); a larger request calls the bit vector's length error
/// (`00b429d0`; never reached). When the word vector (`+0xC`) holds more than `(n + 31) >> 5`
/// words, the surplus is erased (`00b335c0` from the iterator advanced by that many words, with the
/// range checks); the bit count (`+8`) is set; and with `n % 32` bits in the last word, the
/// bits above them are masked off. Returns `n / 32` when `n % 32` is zero, else the address
/// of the word that was masked.
pub fn set_bit_count(e: &mut Engine, this: Ptr, n: u32) -> u32 {
    let t = this.addr();
    let words = n.wrapping_add(0x1F) >> 5;
    let vector = t + 0x0C;
    let held = (e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
        >> 2) as u32;
    if words < held {
        let last = e.mem.u32(vector + 0x10);
        let last_proxy = checked_iterator(e, vector, last);
        let first = e.mem.u32(vector + 0x0C);
        let first_proxy = checked_iterator(e, vector, first);
        let (advanced_proxy, advanced) = e.with_stack(8, |e, iterator| {
            e.mem.set_u32(iterator.addr(), first_proxy);
            e.mem.set_u32(iterator.addr() + 4, first);
            typed_call!(
                FAMILY,
                0x00b2_e330,
                super::geometry_storage::advance_words(
                    e,
                    Ptr::new(OneWord::one_word(iterator)),
                    words
                )
            );
            (e.mem.u32(iterator.addr()), e.mem.u32(iterator.addr() + 4))
        });
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b3_35c0,
                run_00b32410::word_vector_erase(
                    e,
                    Ptr::new(vector),
                    out.cast(),
                    advanced_proxy,
                    advanced,
                    last_proxy,
                    last
                )
            );
        });
    }
    e.mem.set_u32(t + 8, n);
    let remainder = n % 0x20;
    if remainder == 0 {
        return n / 0x20;
    }
    let index = words.wrapping_sub(1);
    let word = vector_at(e, vector, index, 4);
    let mask = (1u32 << (remainder & 31)).wrapping_sub(1);
    let current = e.mem.u32(word);
    e.mem.set_u32(word, mask & current);
    word
}

// Typed from 00b42030
/// The constructor of a `std::vector<unsigned long>` filled with copies of a word (the engine
/// map gives it no name; `thiscall`, two arguments, `RET 8`: the count and the address of the
/// value): builds the proxy (`00b326e0`, with a dummy stack word) and fills the vector
/// (`00b32600`). Returns `this`.
pub fn construct_bit_words(e: &mut Engine, this: Ptr, count: u32, value: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00b3_26e0,
        run_00b32410::vector_construct_proxy(e, this.cast(), 0)
    );
    typed_call!(
        FAMILY,
        0x00b3_2600,
        run_00b32410::word_vector_construct_fill(e, this.cast(), count, value)
    );
    this
}

// Typed from 00b420a0
/// The difference of two word-vector iterators (`thiscall`,
/// one argument, `RET 4`; each is a proxy and an address): both need the same nonzero proxy (else
/// the invalid-parameter path, `00ec7c56`); the result is `(this.position - other.position) >> 2`
/// (arithmetic).
pub fn word_distance(e: &mut Engine, this: Ptr, other: Ptr) -> i32 {
    let (a, b) = (this.addr(), other.addr());
    if e.mem.u32(a) == 0 || e.mem.u32(a) != e.mem.u32(b) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(a + 4).wrapping_sub(e.mem.u32(b + 4)) as i32 >> 2
}

// Typed from 00b420f0
/// The word of a bit reference (`fastcall`, `this` only; the
/// reference is a proxy, a word address and a bit offset at `+8`): the proxy and the address must
/// be nonzero (else the invalid-parameter path, `00ec7c56`); the bit position is the offset plus
/// 32 bits for each word between the address and the base word of the reference (`00b42c60`),
/// and it must be below the bit count (`+8`) of the vector the proxy belongs to (else the same
/// path). Returns the word address.
pub fn bit_word(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    if e.mem.u32(t) == 0 || e.mem.u32(t + 4) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let offset = e.mem.u32(t + 8);
    let base = typed_call!(
        FAMILY,
        0x00b4_2c60,
        checked_vectors::first_bit_word(e, this)
    );
    let position =
        ((e.mem.u32(t + 4).wrapping_sub(base) as i32 >> 2) << 5).wrapping_add(offset as i32) as u32;
    let owner = if e.mem.u32(t) == 0 {
        0
    } else {
        e.mem.u32(e.mem.u32(t))
    };
    if position >= e.mem.u32(owner + 8) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(t + 4)
}

/// The `_Insert_n` prologue for the pair vector (8-byte elements): the same decisions as the
/// other instances, in shifted sizes.
enum Room {
    Nothing,
    TooLong,
    Grow(u32),
    Fits,
}

fn insert_room(e: &Engine, vector: u32, limit: u32, count: u32) -> Room {
    // The exe tests `limit > 0` before using the limit (a constant, so the 1 is never used).
    let limit = limit.max(1);
    let capacity = entry_capacity(e, vector);
    if count == 0 {
        return Room::Nothing;
    }
    let len = (e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
        >> 3) as u32;
    if limit.wrapping_sub(len) < count {
        return Room::TooLong;
    }
    let required = len.wrapping_add(count);
    if capacity >= required {
        return Room::Fits;
    }
    // A valid signed byte span holds at most 0x0FFF_FFFF pairs, below the growth limit.
    let mut grown = if limit.wrapping_sub(capacity >> 1) < capacity {
        0
    } else {
        (capacity >> 1).wrapping_add(capacity)
    };
    if grown < required {
        grown = required;
    }
    Room::Grow(grown)
}

// Typed from 00b42180
/// Checked insertion of 8-byte leaf pairs. The exception frame for partial construction is
/// omitted under ADR-0013.
pub fn insert_leaf_pairs(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    match insert_room(e, t, 0x1fff_ffff, count) {
        Room::Nothing => {}
        Room::TooLong => {
            typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        }
        Room::Grow(capacity) => {
            let storage = typed_call!(
                FAMILY,
                0x00b4_2df0,
                checked_vectors::allocate_pairs(e, capacity, 0u32)
            );
            let first = e.mem.u32(t + 0x0C);
            let copied = typed_call!(
                FAMILY,
                0x00b4_31e0,
                checked_vectors::copy_pair_range(e, first, position, storage, t + 8)
            );
            typed_call!(
                FAMILY,
                0x00b4_2f40,
                checked_vectors::fill_pairs(e, copied, count, value, t + 8, 0, 0)
            );
            let filled = copied.wrapping_add(count.wrapping_mul(8));
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b4_31e0,
                checked_vectors::copy_pair_range(e, position, last, filled, t + 8)
            );
            let len = (e.mem.u32(t + 0x10).wrapping_sub(e.mem.u32(t + 0x0C)) as i32 >> 3) as u32;
            let new_len = len.wrapping_add(count);
            if e.mem.u32(t + 0x0C) != 0 {
                // The loop that destroys the old elements has nothing to run.
                let mut element = e.mem.u32(t + 0x0C);
                let last = e.mem.u32(t + 0x10);
                while element != last {
                    element = element.wrapping_add(8);
                }
                let block = e.mem.u32(t + 0x0C);
                e.call(OPERATOR_DELETE, &args![block]);
            }
            e.mem
                .set_u32(t + 0x14, storage.wrapping_add(capacity.wrapping_mul(8)));
            e.mem
                .set_u32(t + 0x10, storage.wrapping_add(new_len.wrapping_mul(8)));
            e.mem.set_u32(t + 0x0C, storage);
        }
        Room::Fits => {
            let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 >> 3) as u32;
            let temporary = [e.mem.u32(value.addr()), e.mem.u32(value.addr() + 4)];
            if after < count {
                let last = e.mem.u32(t + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b4_31e0,
                    checked_vectors::copy_pair_range(
                        e,
                        position,
                        last,
                        position.wrapping_add(count.wrapping_mul(8)),
                        t + 8
                    )
                );
                e.with_stack(8, |e, copy| {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(copy.addr() + 4 * i, *word);
                    }
                    let last = e.mem.u32(t + 0x10);
                    let surplus =
                        count.wrapping_sub((last.wrapping_sub(position) as i32 >> 3) as u32);
                    typed_call!(
                        FAMILY,
                        0x00b4_2f40,
                        checked_vectors::fill_pairs(e, last, surplus, copy, t + 8, 0, 0)
                    );
                });
                let end = e.mem.u32(t + 0x10).wrapping_add(count.wrapping_mul(8));
                e.mem.set_u32(t + 0x10, end);
                let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(8));
                let mut element = position;
                while element != stop {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(element + 4 * i, *word);
                    }
                    element = element.wrapping_add(8);
                }
            } else {
                let old_last = e.mem.u32(t + 0x10);
                let tail = old_last.wrapping_sub(count.wrapping_mul(8));
                let this_last = e.mem.u32(t + 0x10);
                let end = typed_call!(
                    FAMILY,
                    0x00b4_3010,
                    checked_vectors::copy_pair_tail(e, tail, old_last, this_last, t + 8)
                );
                e.mem.set_u32(t + 0x10, end);
                typed_call!(
                    FAMILY,
                    0x00b4_2da0,
                    checked_vectors::move_pairs_backward(e, position, tail, old_last)
                );
                let stop = position.wrapping_add(count.wrapping_mul(8));
                let mut element = position;
                while element != stop {
                    for (i, word) in (0u32..).zip(temporary.iter()) {
                        e.mem.set_u32(element + 4 * i, *word);
                    }
                    element = element.wrapping_add(8);
                }
            }
        }
    }
}
