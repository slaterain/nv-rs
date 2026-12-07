//! `__RTDynamicCast` (`00ec43fb`, the C++ cast down or across a class hierarchy) and the
//! class-hierarchy searches it picks from by the class hierarchy's attributes (batch core-012,
//! LIBCMT's run-time type information of MSVC 2008): `FindSITargetTypeInstance`,
//! `FindMITargetTypeInstance` and `FindVITargetTypeInstance`, with the `std::bad_cast` constructor
//! a failed reference cast throws. `FindCompleteObject` and `PMDtoOffset` are `string.rs`'s.
//!
//! The cast's structured exception frame (`__SEH_prolog4`, scope table `0117fc68`) is not modelled,
//! as in the translation: an object without RTTI records stops the run where the exe's `__except`
//! block (`seh.rs`) would throw `std::__non_rtti_object`.
//!
//! The records are the game's own RTTI: the complete object locator (`+4` the subobject's offset,
//! `+8` the constructor displacement offset, `+0x10` the class hierarchy descriptor), the class
//! hierarchy descriptor (`+4` its attributes: bit 0 multiple, bit 1 virtual inheritance; `+8` the
//! base count, `+0xc` the base class array), and each base class descriptor (`+0` its type
//! descriptor, `+4` the bases it contains, `+8` the `PMD`, `+0x14` its attributes, `+0x18` its own
//! class hierarchy descriptor). Two type descriptors are the same type when their addresses are
//! equal or their decorated names (`+8`) compare equal (`strcmp`).
//!
//! The searches take the complete object locator in `EAX`, first, then their stack words.

use super::{string, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `std::bad_cast`'s vtable (`010f1fc4`).
const BAD_CAST_VTABLE: u32 = 0x010f_1fc4;
/// The text a failed reference cast's `std::bad_cast` is made from (`010f1f08`, the bad cast's
/// message), the throw information it is thrown with (`0116cdb8`) and `_CxxThrowException`
/// (`00ec7894`, stdcall: the object and its throw information).
const BAD_CAST_TEXT: u32 = 0x010f_1f08;
const BAD_CAST_THROW_INFO: u32 = 0x0116_cdb8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;

/// Whether the type descriptors at `a` and `b` are the same type: the same address, or names
/// (`+8`) that `strcmp` finds equal.
fn same_type(e: &mut Engine, a: u32, b: u32) -> bool {
    a == b
        || typed_call!(
            FAMILY,
            0x00ec_6da0,
            string::strcmp(e, a.wrapping_add(8), b.wrapping_add(8))
        ) == 0
}

/// Whether the base class descriptor at `base` is of type `ty`.
fn base_is(e: &mut Engine, base: u32, ty: u32) -> bool {
    let td = e.mem.u32(base);
    same_type(e, td, ty)
}

/// The offset of the base class descriptor `base` in the complete object (`PMDtoOffset` on its
/// `PMD`, `+8`).
fn base_offset(e: &mut Engine, base: u32, complete: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ec_4179,
        string::pmd_to_offset(e, base.wrapping_add(8), complete)
    )
}

/// A base class descriptor's attribute byte (`+0x14`).
fn attributes(e: &Engine, base: u32) -> u8 {
    e.mem.u8(base.wrapping_add(0x14))
}

/// The class hierarchy of a complete object locator: its base count and its base class array.
fn hierarchy(e: &Engine, locator: u32) -> (u32, u32) {
    let hierarchy = e.mem.u32(locator.wrapping_add(0x10));
    (
        e.mem.u32(hierarchy.wrapping_add(8)),
        e.mem.u32(hierarchy.wrapping_add(0xc)),
    )
}

/// The `index`th base of the base class array of the class hierarchy `own` (a target's own one).
fn own_base(e: &Engine, own: u32, index: u32) -> u32 {
    let bases = e.mem.u32(own.wrapping_add(0xc));
    e.mem.u32(bases.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00ec4102
/// `FindSITargetTypeInstance`, single inheritance: the complete object locator in `EAX`, then
/// (source type, target type). The base class array is searched for the target; from the entry
/// after it on, for the source, which must come before any entry whose attributes have bit 2 set
/// (that answers null). Answers the target's base class descriptor when the source follows it,
/// else null.
pub fn find_si_target_type_instance(e: &mut Engine, locator: u32, source: u32, target: u32) -> u32 {
    let (count, bases) = hierarchy(e, locator);
    let mut i = 0u32;
    while i < count {
        let base = e.mem.u32(bases.wrapping_add(i.wrapping_mul(4)));
        if base_is(e, base, target) {
            for j in i + 1..count {
                let later = e.mem.u32(bases.wrapping_add(j.wrapping_mul(4)));
                if attributes(e, later) & 4 != 0 {
                    return 0;
                }
                if base_is(e, later, source) {
                    return base;
                }
            }
            return 0;
        }
        i += 1;
    }
    0
}

// Typed from 00ec419d
/// `FindMITargetTypeInstance`, multiple inheritance: the complete object locator in `EAX`, then
/// (complete object, source type, the source subobject's offset, target type). One walk of the base
/// class array keeps the target found (its index, its descriptor and the bases it contains) and the
/// source found at the given offset (`PMDtoOffset`); the target is only looked for more than its
/// contained bases past the last one found (unsigned). The target after the source: null when the
/// target's attributes have bit 0 or 1 set or the source's bit 0, else the target. The source after
/// the target: outside the target's bases, null when the target's attributes have bit 0 or 1 set;
/// inside them, a target with its own hierarchy (attribute 0x40) answers null when the source's
/// entry there (at the index difference) has bit 0 set, else the target; otherwise a target at
/// index 0 with a source whose bit 0 is set answers null, else the target. Null when the walk ends.
pub fn find_mi_target_type_instance(
    e: &mut Engine,
    locator: u32,
    complete: u32,
    source: u32,
    offset: u32,
    target: u32,
) -> u32 {
    let (count, bases) = hierarchy(e, locator);
    let mut target_index = u32::MAX;
    let mut target_base = 0u32;
    let mut source_base = 0u32;
    let mut contained = 0u32;
    for i in 0..count {
        let base = e.mem.u32(bases.wrapping_add(i.wrapping_mul(4)));
        if i.wrapping_sub(target_index) > contained && base_is(e, base, target) {
            if source_base != 0 {
                let public = attributes(e, base) & 3 == 0 && attributes(e, source_base) & 1 == 0;
                return if public { base } else { 0 };
            }
            target_index = i;
            target_base = base;
            contained = e.mem.u32(base.wrapping_add(4));
        }
        if !(base_is(e, base, source) && base_offset(e, base, complete) == offset) {
            continue;
        }
        if target_base == 0 {
            source_base = base;
            continue;
        }
        let difference = i.wrapping_sub(target_index);
        let source_public = attributes(e, base) & 1 == 0;
        if difference > contained {
            return if attributes(e, target_base) & 3 == 0 && source_public {
                target_base
            } else {
                0
            };
        }
        if attributes(e, target_base) & 0x40 != 0 {
            let own = e.mem.u32(target_base.wrapping_add(0x18));
            let entry = own_base(e, own, difference);
            return if attributes(e, entry) & 1 != 0 {
                0
            } else {
                target_base
            };
        }
        return if target_index != 0 || source_public {
            target_base
        } else {
            0
        };
    }
    0
}

// Typed from 00ec42a5
/// `FindVITargetTypeInstance`, virtual inheritance: the complete object locator in `EAX`, then
/// (complete object, source type, the source subobject's offset, target type). One walk of the base
/// class array: a target (looked for as in the multiple-inheritance search) becomes the current
/// one, and the public target too when its attributes have neither bit 0 nor 1. A source at the
/// given offset outside the current target's bases becomes the public source when its attributes
/// have neither bit 0 nor 2. Inside them, while the cast is unambiguous: through a target with its
/// own hierarchy (attribute 0x40) the source's entry there decides (bit 0 makes the cast ambiguous,
/// bit 2 clear lets it through); otherwise a target at index 0 with a source whose bit 0 is set
/// makes it ambiguous, and the source goes through. A source let through records the target with
/// its offset (`PMDtoOffset`), and a second one at another offset answers null. At the end: the
/// recorded target while the cast is unambiguous; else, with a public source, the public target;
/// else null.
pub fn find_vi_target_type_instance(
    e: &mut Engine,
    locator: u32,
    complete: u32,
    source: u32,
    offset: u32,
    target: u32,
) -> u32 {
    let (count, bases) = hierarchy(e, locator);
    let mut target_index = u32::MAX;
    let mut result_offset = u32::MAX;
    let mut target_base = 0u32;
    let mut result = 0u32;
    let mut public_source = 0u32;
    let mut public_target = 0u32;
    let mut contained = 0u32;
    let mut unambiguous = true;
    for i in 0..count {
        let base = e.mem.u32(bases.wrapping_add(i.wrapping_mul(4)));
        if i.wrapping_sub(target_index) > contained && base_is(e, base, target) {
            if attributes(e, base) & 3 == 0 {
                public_target = base;
            }
            target_index = i;
            contained = e.mem.u32(base.wrapping_add(4));
            target_base = base;
        }
        if !(base_is(e, base, source) && base_offset(e, base, complete) == offset) {
            continue;
        }
        let difference = i.wrapping_sub(target_index);
        if difference > contained {
            if attributes(e, base) & 5 == 0 {
                public_source = base;
            }
            continue;
        }
        if !unambiguous {
            continue;
        }
        let through = if attributes(e, target_base) & 0x40 != 0 {
            let own = e.mem.u32(target_base.wrapping_add(0x18));
            let entry = own_base(e, own, difference);
            let bits = e.mem.u32(entry.wrapping_add(0x14));
            if bits & 1 != 0 {
                unambiguous = false;
            }
            bits & 4 == 0
        } else {
            if target_index == 0 && attributes(e, base) & 1 != 0 {
                unambiguous = false;
            }
            true
        };
        if unambiguous && through {
            let at = base_offset(e, target_base, complete);
            if result != 0 && result_offset != at {
                return 0;
            }
            result = target_base;
            result_offset = at;
        }
    }
    if unambiguous && result != 0 {
        result
    } else if public_source == 0 {
        0
    } else {
        public_target
    }
}

// Typed from 00ec43fb
/// `__RTDynamicCast`, cdecl: (object, the vftable's displacement in it, source type, target type,
/// whether the cast is to a reference). A null object answers null. Otherwise the complete object
/// (`FindCompleteObject`) and the source subobject's offset in it (the object less the
/// displacement and the complete object) go to the search the class hierarchy's attributes pick
/// (`+4` of the hierarchy the complete object locator at the vtable's `-4` names: bit 0 clear
/// single, else bit 1 clear multiple, else virtual inheritance). A target found answers the
/// complete object plus its offset (`PMDtoOffset`). None answers null for a pointer cast; for a
/// reference cast a `std::bad_cast` from the text at `010f1f08` is made in a local and thrown
/// (`_CxxThrowException` with `0116cdb8`), which does not return in the exe; if it does, the run
/// stops.
pub fn rt_dyn_cast(
    e: &mut Engine,
    object: u32,
    vf_delta: u32,
    source: u32,
    target: u32,
    is_reference: u32,
) -> u32 {
    if object == 0 {
        return 0;
    }
    let complete = typed_call!(FAMILY, 0x00ec_40ec, string::find_complete_object(e, object));
    let vtable = e.mem.u32(object);
    let locator = e.mem.u32(vtable.wrapping_sub(4));
    let offset = object.wrapping_sub(vf_delta).wrapping_sub(complete);
    let hierarchy = e.mem.u32(locator.wrapping_add(0x10));
    let kind = e.mem.u32(hierarchy.wrapping_add(4));
    let found = if kind & 1 == 0 {
        typed_call!(
            FAMILY,
            0x00ec_4102,
            find_si_target_type_instance(e, locator, source, target)
        )
    } else if kind & 2 == 0 {
        typed_call!(
            FAMILY,
            0x00ec_419d,
            find_mi_target_type_instance(e, locator, complete, source, offset, target)
        )
    } else {
        typed_call!(
            FAMILY,
            0x00ec_42a5,
            find_vi_target_type_instance(e, locator, complete, source, offset, target)
        )
    };
    if found != 0 {
        return base_offset(e, found, complete).wrapping_add(complete);
    }
    if is_reference == 0 {
        return 0;
    }
    e.with_stack(0xc, |e, exception| {
        let exception = exception.addr();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_79c4,
            bad_cast_from_text(e, exception, BAD_CAST_TEXT)
        );
        e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_CAST_THROW_INFO]);
    });
    panic!("__RTDynamicCast: _CxxThrowException returned (std::bad_cast from {object:08x})")
}

// Typed from 00ec79c4
/// `std::bad_cast::bad_cast(const char*)`, thiscall, one stack word (`RET 4`): the text. The
/// `std::exception` constructor is given the address of the word holding it, then the `bad_cast`
/// vtable (`010f1fc4`) is stored. Answers `this`.
pub fn bad_cast_from_text(e: &mut Engine, this: u32, text: u32) -> u32 {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), text);
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_78f1,
            super::misc4::exception_from_text(e, this, word.addr())
        );
    });
    e.mem.set_u32(this, BAD_CAST_VTABLE);
    this
}

/// This file's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00ec_4102,
            find_si_target_type_instance(u32, u32, u32) -> u32
        ),
        entry!(
            0x00ec_419d,
            find_mi_target_type_instance(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00ec_42a5,
            find_vi_target_type_instance(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_43fb, rt_dyn_cast(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ec_79c4, bad_cast_from_text(u32, u32) -> u32),
    ]
}
