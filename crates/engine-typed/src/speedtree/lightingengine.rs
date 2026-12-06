//! Leaf lighting, including the tree file's lighting parameters.

use super::{
    branch,
    file_access::{self, FileAccess},
    tree_setup, FAMILY,
};
use crate::forms::{self, debug_string};
use crate::image;
use crate::scene;
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet_bits, x87_store32,
    x87_sub,
};
use engine_core::{args, typed_call, Engine};

fn fld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

fn operand(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at))
}

fn fstp(e: &mut Engine, at: u32, value: f64) {
    e.mem.set_u32(at, x87_store32(value));
}

fn pushed_float(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

fn throw_parse_error(e: &mut Engine) -> ! {
    e.with_stack(0x1c, |e, text| {
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            debug_string::construct_from_text(e, text.addr(), 0x010a_5630)
        );
        e.with_stack(0x28, |e, error| {
            typed_call!(
                FAMILY,
                0x00b0_9480,
                super::tree_file::construct_parse_error(
                    e,
                    Ptr::new(OneWord::one_word(error)),
                    Ptr::new(OneWord::one_word(text)),
                    0u32
                )
            );
            e.call(0x00ec_7894, &args![error, 0x0117_0384u32]);
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

image! {
    /// `CLightingEngine` (Xbox PDB), 0xB0 bytes on the PC as on the Xbox (no `std::vector`
    /// member); the offsets agree with this unit's code.
    pub struct CLightingEngine / LightingEngineImage: 0xB0 {
        /// `m_eBranchLightingMethod` (Xbox PDB).
        0x00 m_eBranchLightingMethod: u32,
        /// `m_afBranchMaterial` (Xbox PDB): 13 floats.
        0x04 m_afBranchMaterial: [f32; 13],
        /// `m_eLeafLightingMethod` (Xbox PDB).
        0x38 m_eLeafLightingMethod: u32,
        /// `m_afLeafMaterial` (Xbox PDB): 13 floats.
        0x3C m_afLeafMaterial: [f32; 13],
        /// `m_fLeafLightingAdjustmentScalar` (Xbox PDB).
        0x70 m_fLeafLightingAdjustmentScalar: f32,
        /// `m_eStaticLightingStyle` (Xbox PDB): bit 0 colours the leaves, bit 1 adjusts them.
        0x74 m_eStaticLightingStyle: u32,
        /// `m_eFrondLightingMethod` (Xbox PDB).
        0x78 m_eFrondLightingMethod: u32,
        /// `m_afFrondMaterial` (Xbox PDB): 13 floats.
        0x7C m_afFrondMaterial: [f32; 13],
    }
}

/// The statics of the light set-up (the addresses are matched by their uses): the eight
/// enabled bytes (`011f8d50`) and the table of eight 0x40-byte light entries (`011ad168`):
/// direction or position `+0` (three floats), colour coefficients `+0xC`, `+0x18` (three floats
/// each), a type float at `+0x30` (0: directional) and the attenuation terms at `+0x34`,
/// `+0x38` and `+0x3C`.
const LIGHT_ENABLED: u32 = 0x011f_8d50;
const LIGHT_TABLE: u32 = 0x011a_d168;

// Typed from 00b2a1c0
/// `CVec3::operator+=` (unnamed in the engine map): adds the three floats of `other` to `this`,
/// one component at a time. Returns `this`.
pub fn add_vector(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    for axis in 0..3u32 {
        let sum = x87_add(
            fld(e, this.addr() + 4 * axis),
            operand(e, other.addr() + 4 * axis),
        );
        fstp(e, this.addr() + 4 * axis, sum);
    }
    this
}

/// The three floats at `source` through the x87 stack (a quiet copy of each) to `target`.
fn copy_vector(e: &mut Engine, target: u32, source: u32) {
    for axis in 0..3u32 {
        let bits = pushed_float(e, source + 4 * axis);
        e.mem.set_u32(target + 4 * axis, bits);
    }
}

/// Clamps a colour component to 0..1 as the exe's tests do: a value below zero becomes 0, one
/// above 1 becomes 1, a NaN stays (the other values are copied through the x87 stack).
fn clamp_component(e: &mut Engine, address: u32) {
    let zero: f64 = e.global(0x0101_2060);
    let one: f64 = e.global(0x0101_2070);
    let value = fld(e, address);
    if value < zero {
        e.mem.set_f32(address, 0.0);
    } else if value > one {
        e.mem.set_f32(address, 1.0);
    } else {
        let bits = pushed_float(e, address);
        e.mem.set_u32(address, bits);
    }
}

// Typed from 00b2a210
/// `CLightingEngine::ComputeLeafStaticLighting` (Xbox PDB). The two style bits control colour
/// and adjustment. The first pointer is the centre of the tree bounds.
pub fn compute_leaf_lighting(
    e: &mut Engine,
    this: Ptr<CLightingEngine>,
    centre: u32,
    lods: u32,
    count: i32,
) {
    if e.get(this, CLightingEngine::m_eLeafLightingMethod) != 1
        || e.get(this, CLightingEngine::m_eStaticLightingStyle) == 0
    {
        return;
    }
    let base = this.addr();
    let mut level = 0i32;
    while level < count {
        // The frame: two iterators (8 bytes each), then vectors of 12 bytes: the leaf colour,
        // the best light vector, the sum, the light, its normalisation, the difference, the
        // ambient and diffuse terms and the working results.
        e.with_stack(0xA0, |e, frame| {
            let f = frame.addr();
            let (iterator, end) = (f, f + 8);
            let (colour, best, sum, light) = (f + 0x10, f + 0x1C, f + 0x28, f + 0x34);
            let (direction, difference) = (f + 0x40, f + 0x4C);
            let (ambient, diffuse) = (f + 0x58, f + 0x64);
            let (term, scaled, accumulated, shifted) = (f + 0x70, f + 0x7C, f + 0x88, f + 0x94);
            let vector = lods.wrapping_add((level as u32).wrapping_mul(0x18));
            let first = e.mem.u32(vector + 0x0C);
            typed_call!(
                FAMILY,
                0x00b4_2980,
                super::frondengine::construct_guide_iterator(
                    e,
                    Ptr::new(OneWord::one_word(iterator)),
                    first,
                    Ptr::new(OneWord::one_word(vector))
                )
            );
            loop {
                let last = e.mem.u32(vector + 0x10);
                typed_call!(
                    FAMILY,
                    0x00b4_2980,
                    super::frondengine::construct_guide_iterator(
                        e,
                        Ptr::new(OneWord::one_word(end)),
                        last,
                        Ptr::new(OneWord::one_word(vector))
                    )
                );
                if typed_call!(
                    FAMILY,
                    0x00b2_ac30,
                    tree_setup::iterators_equal(e, Ptr::new(iterator), Ptr::new(end))
                ) {
                    break;
                }
                let leaf_of = |e: &mut Engine| {
                    let slot = typed_call!(
                        FAMILY,
                        0x00b2_ab50,
                        tree_setup::iterator_deref(e, Ptr::new(iterator))
                    );
                    e.mem.u32(slot)
                };
                let normal = leaf_of(e) + 0x1C;
                let position = leaf_of(e) + 4;
                let leaf = leaf_of(e);
                typed_call!(
                    FAMILY,
                    0x00b4_0430,
                    super::billboardleaf::get_color(
                        e,
                        Ptr::new(OneWord::one_word(leaf)),
                        Ptr::new(OneWord::one_word(colour))
                    )
                );
                for offset in [0u32, 4, 8] {
                    e.mem.set_f32(best + offset, 0.0);
                }
                let mut best_dot = pushed_float(e, 0x0101_2054);
                for offset in [0u32, 4, 8] {
                    e.mem.set_f32(sum + offset, 0.0);
                }
                for light_index in 0..8u32 {
                    if e.global::<u8>(LIGHT_ENABLED + light_index) == 0 {
                        continue;
                    }
                    let entry = LIGHT_TABLE + (light_index << 6);
                    copy_vector(e, light, entry);
                    let zero: f64 = e.global(0x0101_2060);
                    let source = if fld(e, entry + 0x30) == zero {
                        light
                    } else {
                        typed_call!(
                            FAMILY,
                            0x00b1_3040,
                            branch::difference_of(
                                e,
                                Ptr::new(light),
                                Ptr::new(difference),
                                Ptr::new(position)
                            )
                        )
                        .addr()
                    };
                    for offset in [0u32, 4, 8] {
                        let word = e.mem.u32(source + offset);
                        e.mem.set_u32(direction + offset, word);
                    }
                    typed_call!(
                        FAMILY,
                        0x00b1_2790,
                        branch::normalize(e, Ptr::new(direction))
                    );
                    let mut dot = x87_store32(
                        (typed_call!(
                            FAMILY,
                            0x00b2_a180,
                            super::frond_leaf_geometry::dot(
                                e,
                                Ptr::new(OneWord::one_word(direction)),
                                Ptr::new(OneWord::one_word(normal))
                            )
                        ) as f64),
                    );
                    // `FCOMPP` of the best against the new dot: it takes over unless best > dot.
                    if x87_load32(best_dot) <= x87_load32(dot) {
                        best_dot = dot;
                        for offset in [0u32, 4, 8] {
                            let word = e.mem.u32(light + offset);
                            e.mem.set_u32(best + offset, word);
                        }
                    }
                    if x87_load32(dot) < zero {
                        dot = 0.0f32.to_bits();
                    }
                    let adjustment = pushed_float(e, base + 0x70);
                    let weighted = x87_mul(x87_load32(dot), x87_sub(1.0, x87_load32(adjustment)));
                    dot = x87_store32(x87_add(weighted, x87_m32(adjustment)));
                    if e.get(this, CLightingEngine::m_eStaticLightingStyle) & 1 == 0 {
                        continue;
                    }
                    copy_vector(e, ambient, base + 0x60);
                    let mut products = [0u32; 3];
                    for (offset, product) in [0, 4, 8].into_iter().zip(&mut products) {
                        *product = x87_mul_store32(
                            e.mem.u32(base + 0x48 + offset),
                            e.mem.u32(entry + 0x18 + offset),
                        );
                    }
                    for (offset, bits) in [0, 4, 8].into_iter().zip(products) {
                        e.mem.set_u32(diffuse + offset, x87_quiet_bits(bits));
                    }
                    let mut attenuation = 1.0f32.to_bits();
                    if fld(e, entry + 0x30) != zero {
                        let distance = typed_call!(
                            scene::FAMILY,
                            0x00b0_4d40,
                            scene::speedtree::distance(e, Ptr::new(position), Ptr::new(light))
                        );
                        let distance = distance.to_bits();
                        let linear = x87_add(
                            x87_mul(fld(e, entry + 0x38), x87_m32(distance)),
                            operand(e, entry + 0x34),
                        );
                        let quadratic = x87_mul(
                            x87_mul(fld(e, entry + 0x3C), x87_m32(distance)),
                            x87_m32(distance),
                        );
                        let divisor = x87_store32(x87_add(linear, quadratic));
                        if x87_load32(divisor) != zero {
                            attenuation = x87_store32(x87_div(1.0, x87_load32(divisor)));
                        }
                    }
                    let mut terms = [0u32; 3];
                    for (offset, term_bits) in [0, 4, 8].into_iter().zip(&mut terms) {
                        let coefficient = x87_mul(fld(e, entry + 0xC + offset), x87_m32(dot));
                        *term_bits = x87_store32(x87_mul(fld(e, colour + offset), coefficient));
                    }
                    for (offset, bits) in [0, 4, 8].into_iter().zip(terms) {
                        e.mem.set_u32(term + offset, x87_quiet_bits(bits));
                    }
                    let lit = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        super::geometry::add_vec3(
                            e,
                            Ptr::new(OneWord::one_word(diffuse)),
                            Ptr::new(OneWord::one_word(scaled)),
                            Ptr::new(OneWord::one_word(term))
                        )
                    )
                    .addr();
                    let faded = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        super::geometry::scale_vec3(
                            e,
                            Ptr::new(OneWord::one_word(lit)),
                            Ptr::new(OneWord::one_word(accumulated)),
                            f32::from_bits(x87_quiet_bits(attenuation))
                        )
                    )
                    .addr();
                    let total = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        super::geometry::add_vec3(
                            e,
                            Ptr::new(OneWord::one_word(ambient)),
                            Ptr::new(OneWord::one_word(shifted)),
                            Ptr::new(OneWord::one_word(faded))
                        )
                    )
                    .addr();
                    typed_call!(
                        FAMILY,
                        0x00b2_a1c0,
                        add_vector(e, Ptr::new(sum), Ptr::new(total))
                    );
                }
                for offset in [0u32, 4, 8] {
                    clamp_component(e, sum + offset);
                }
                let style = e.get(this, CLightingEngine::m_eStaticLightingStyle);
                if style & 1 != 0 {
                    let leaf = leaf_of(e);
                    typed_call!(
                        FAMILY,
                        0x00b4_04c0,
                        super::billboardleaf::set_color(
                            e,
                            Ptr::new(OneWord::one_word(leaf)),
                            Ptr::new(OneWord::one_word(sum)),
                            0u8
                        )
                    );
                }
                let style = e.get(this, CLightingEngine::m_eStaticLightingStyle);
                if style & 2 != 0 {
                    let leaf = leaf_of(e);
                    let adjustment = pushed_float(e, base + 0x70);
                    typed_call!(
                        FAMILY,
                        0x00b4_0210,
                        super::billboardleaf::adjust_static_lighting(
                            e,
                            Ptr::new(OneWord::one_word(leaf)),
                            Ptr::new(centre),
                            Ptr::new(OneWord::one_word(best)),
                            f32::from_bits(adjustment)
                        )
                    );
                }
                typed_call!(
                    FAMILY,
                    0x00b2_abc0,
                    tree_setup::iterator_next(e, Ptr::new(iterator))
                );
            }
        });
        level += 1;
    }
}

// Typed from 00b2a940
/// `CLightingEngine::Parse` (Xbox PDB): reads tagged entries of the lighting chunk until the tag
/// 8001: 8002 the branch lighting method (`+0`), 8003 its 13 material floats (`+4`), 8004 the
/// leaf method (`+0x38`), 8005 its materials (`+0x3C`), 8006 the leaf adjustment scalar
/// (`+0x70`, a float), 8007 the static lighting style (`+0x74`), 8008 the frond method (`+0x78`)
/// and 8009 its materials (`+0x7C`); any other tag throws "malformed lighting information".
///
/// The exception frame is not translated.
pub fn parse(e: &mut Engine, this: Ptr<CLightingEngine>, access: Ptr<FileAccess>) {
    let base = this.addr();
    let materials = |e: &mut Engine, offset: u32| {
        for index in 0..13u32 {
            let value = typed_call!(FAMILY, 0x00b3_ed20, file_access::parse_float(e, access));
            e.mem.set_u32(base + offset + 4 * index, value.to_bits());
        }
    };
    let mut tag = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, access));
    loop {
        match tag.wrapping_sub(0x1F42) {
            0 => {
                let method = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, access));
                e.mem.set_i32(base, method);
            }
            1 => materials(e, 4),
            2 => {
                let method = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, access));
                e.mem.set_i32(base + 0x38, method);
            }
            3 => materials(e, 0x3C),
            4 => {
                let value = typed_call!(FAMILY, 0x00b3_ed20, file_access::parse_float(e, access));
                e.mem.set_u32(base + 0x70, value.to_bits());
            }
            5 => {
                let style = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, access));
                e.mem.set_i32(base + 0x74, style);
            }
            6 => {
                let method = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, access));
                e.mem.set_i32(base + 0x78, method);
            }
            7 => materials(e, 0x7C),
            _ => throw_parse_error(e),
        }
        tag = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, access));
        if tag == 0x1F41 {
            break;
        }
    }
}
