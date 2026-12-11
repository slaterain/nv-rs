//! Havok class reflection. Parent records precede declared records in indexed lookups.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d472a0
/// The fourth stack field is reserved and has no corresponding image word.
#[allow(clippy::too_many_arguments)]
pub fn initialize_class(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    parent: u32,
    size: u32,
    _reserved: u32,
    interfaces: u32,
    enums: u32,
    enum_count: u32,
    members: u32,
    member_count: u32,
    defaults: u32,
    attributes: u32,
    flags: u32,
    version: u32,
) -> Ptr {
    for (offset, word) in (0..48u32).step_by(4).zip([
        name,
        parent,
        size,
        interfaces,
        enums,
        enum_count,
        members,
        member_count,
        defaults,
        attributes,
        flags,
        version,
    ]) {
        e.mem.set_u32(this.addr() + offset, word);
    }
    this
}
/// `hkString::strCmp` (`00cb0fa0`, cdecl `(first, second)`; zero when equal).
const STR_CMP: u32 = 0x00cb_0fa0;
/// `hkString::strLen` (`00cb10d0`, cdecl `(string)`).
const STR_LEN: u32 = 0x00cb_10d0;
/// `hkOArchive::hkOArchive` (`00d60830`, `this` = the archive, `(stream, byte flag)`).
const OARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;
/// `hkOArchive::write32` (`00d60940`, `this` = the archive, `(value)`).
const OARCHIVE_WRITE32: u32 = 0x00d6_0940;
/// `hkOArchive::write16` (`00d60900`, `this` = the archive, `(value)`: writes the low 16 bits).
const OARCHIVE_WRITE16: u32 = 0x00d6_0900;
/// `hkOArchive::writeRaw` (`00d607b0`, `this` = the archive, `(data, length)`).
const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
/// `hkOArchive::~hkOArchive` (`00d60590`, `this` = the archive).
const OARCHIVE_DESTRUCT: u32 = 0x00d6_0590;
/// `hkClassEnum::writeSignature` (`00db7600`, `this` = the enum record, `(stream)`).
const CLASS_ENUM_WRITE_SIGNATURE: u32 = 0x00db_7600;
/// `hkClassMember::getClassMemberTypeProperties` (`00d868a0`, cdecl `(type)`).
const MEMBER_TYPE_PROPERTIES: u32 = 0x00d8_68a0;
/// `hkClassMember::getSizeInBytes` (`00d86980`, `this` = the member).
const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;
/// The `hkCrc32StreamWriter` constructor (`00db7870`, `this` = the writer, `(initial value)`).
const CRC_WRITER_CONSTRUCT: u32 = 0x00db_7870;
/// The `hkCrc32StreamWriter` checksum accessor (`00db7860`, `this` = the writer).
const CRC_WRITER_GET_CRC: u32 = 0x00db_7860;

// Typed from 00d46cf0
/// `hkCustomAttributes::getAttribute` (Xbox PDB; `this` = the attribute list: data pointer
/// `+0`, count `+4`; `RET 4`): the first twelve-byte entry whose name (its first word) equals
/// `name` under `hkString::strCmp`, answered as the address of the entry's second word, or 0.
pub fn hk_custom_attributes_get_attribute(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let t = this.addr();
    if e.mem.i32(t + 4) <= 0 {
        return 0;
    }
    let mut index = 0u32;
    loop {
        let data = e.mem.u32(t);
        let entry_name = e.mem.u32(data.wrapping_add(index.wrapping_mul(12)));
        if e.call(STR_CMP, &args![entry_name, name]).i32() == 0 {
            let data = e.mem.u32(t);
            return data.wrapping_add(index.wrapping_mul(12)).wrapping_add(4);
        }
        index = index.wrapping_add(1);
        if index as i32 >= e.mem.i32(t + 4) {
            return 0;
        }
    }
}

// Typed from 00d46d40
/// `hkClass::getName` (Xbox PDB): the class record's name pointer (`+0`).
pub fn hk_class_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr())
}

// Typed from 00d46d80
/// A class-chain name test (no map name; `this` = a class record, then `(out, other)`,
/// `RET 8`): walks `other` and its parents and stores 1 at the byte `out` as soon as a class
/// has the name of `this` (`hkString::strCmp` of the two names, `other`'s first), or 0 when
/// the chain ends. Answers `out`.
pub fn is_superclass_of(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> u32 {
    let mut candidate = other;
    while !candidate.is_null() {
        let own_name = typed_call!(FAMILY, 0x00d4_6d40, hk_class_get_name(e, this));
        let candidate_name = typed_call!(FAMILY, 0x00d4_6d40, hk_class_get_name(e, candidate));
        if e.call(STR_CMP, &args![candidate_name, own_name]).i32() == 0 {
            e.mem.set_u8(out.addr(), 1);
            return out.addr();
        }
        candidate = Ptr::new(typed_call!(
            FAMILY,
            0x00d4_6d50,
            super::fields::hk_class_get_parent(e, candidate)
        ));
    }
    e.mem.set_u8(out.addr(), 0);
    out.addr()
}

/// The sum of the word at `field` of the class and of every parent class (the loop the
/// count accessors of `00d46de0`, `00d46e30` and `00d46f00` share).
fn chain_total(e: &mut Engine, this: Ptr, field: u32) -> i32 {
    let t = this.addr();
    let mut total = e.mem.i32(t + field);
    let mut parent = e.mem.u32(t + 4);
    while parent != 0 {
        total = total.wrapping_add(e.mem.i32(parent + field));
        parent = e.mem.u32(parent + 4);
    }
    total
}

// Typed from 00d46de0
/// `hkClass::getNumInterfaces` (Xbox PDB): the class's word at `+0xC` plus those of every
/// parent class.
pub fn hk_class_get_num_interfaces(e: &mut Engine, this: Ptr) -> i32 {
    chain_total(e, this, 0xc)
}

// Typed from 00d46e30
/// No map name: the sum of the class's word at `+0x14` and those of every parent class (the
/// count of the enum records, `+0x10` pointing at twenty-byte entries).
pub fn enum_count(e: &mut Engine, this: Ptr) -> i32 {
    chain_total(e, this, 0x14)
}

/// Finds the record `index` of an array that is spread over a class and its parents (the
/// parents' records first): `count` is the field of each class's own number of records,
/// `array` the field of its record pointer, `stride` a record's size. `total` is the sum of
/// the counts over the chain. An index past the chain falls back to the class's own array.
fn chain_record(e: &mut Engine, this: Ptr, index: i32, total: i32, layout: (u32, u32, u32)) -> u32 {
    let (count, array, stride) = layout;
    let t = this.addr();
    let mut rest = index.wrapping_sub(total);
    if t != 0 {
        let mut class = t;
        loop {
            rest = rest.wrapping_add(e.mem.i32(class + count));
            if rest >= 0 {
                return e
                    .mem
                    .u32(class + array)
                    .wrapping_add((rest as u32).wrapping_mul(stride));
            }
            class = e.mem.u32(class + 4);
            if class == 0 {
                break;
            }
        }
    }
    e.mem.u32(t + array)
}

// Typed from 00d46e50
/// No map name (`this` = a class record, then `index`, `RET 4`): the enum record number
/// `index` counted over the whole class chain, parents first (twenty-byte records); an index
/// out of range answers the class's own enum array.
pub fn enum_at(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let total = typed_call!(FAMILY, 0x00d4_6e30, enum_count(e, this));
    chain_record(e, this, index, total, (0x14, 0x10, 0x14))
}

// Typed from 00d46e90
/// No map name (`this` = a class record, then `name`, `RET 4`): the first enum record of the
/// chain (see [`enum_at`]) whose name (its first word) equals `name` under
/// `hkString::strCmp`, or 0.
pub fn enum_named(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(FAMILY, 0x00d4_6e30, enum_count(e, this)) <= 0 {
        return 0;
    }
    loop {
        let record = typed_call!(FAMILY, 0x00d4_6e50, enum_at(e, this, index));
        let record_name = e.mem.u32(record);
        if e.call(STR_CMP, &args![record_name, name]).i32() == 0 {
            return record;
        }
        index = index.wrapping_add(1);
        if index >= typed_call!(FAMILY, 0x00d4_6e30, enum_count(e, this)) {
            return 0;
        }
    }
}

// Typed from 00d46ee0
/// No map name (`this` = a class record, then `index`, `RET 4`): the class's own enum record
/// number `index` (twenty-byte records at `+0x10`).
pub fn declared_enum_at(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    e.mem
        .u32(this.addr() + 0x10)
        .wrapping_add((index as u32).wrapping_mul(0x14))
}

// Typed from 00d46f00
/// `hkClass::getNumMembers` (Xbox PDB): the class's number of declared members (`+0x1C`) plus
/// those of every parent class.
pub fn hk_class_get_num_members(e: &mut Engine, this: Ptr) -> i32 {
    chain_total(e, this, 0x1c)
}

// Typed from 00d46f20
/// `hkClass::getMember` (Xbox PDB; `this` = a class record, then `index`, `RET 4`): the
/// member record number `index` counted over the whole class chain, parents first
/// (twenty-four-byte records); an index out of range answers the class's own member array.
pub fn hk_class_get_member(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let total = typed_call!(FAMILY, 0x00d4_6f00, hk_class_get_num_members(e, this));
    chain_record(e, this, index, total, (0x1c, 0x18, 0x18))
}

// Typed from 00d46f60
/// `hkClass::getMember` (the second overload, Xbox PDB): a jump to [`hk_class_get_member`].
pub fn hk_class_get_member_ov2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    typed_call!(FAMILY, 0x00d4_6f20, hk_class_get_member(e, this, index))
}

// Typed from 00d46f80
/// `hkClass::getDeclaredMember` (Xbox PDB; `this` = a class record, then `index`, `RET 4`):
/// the class's own member record number `index` (twenty-four-byte records at `+0x18`).
pub fn hk_class_get_declared_member(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    e.mem
        .u32(this.addr() + 0x18)
        .wrapping_add((index as u32).wrapping_mul(0x18))
}

// Typed from 00d46f90
/// No map name (`this` = a class record, then `name`, `RET 4`): the first of the class's own
/// member records whose name (its first word) equals `name` under `hkString::strCmp`, or 0.
pub fn declared_member_named(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6f70,
        super::fields::hk_class_get_num_declared_members(e, this)
    ) <= 0
    {
        return 0;
    }
    loop {
        let member = typed_call!(
            FAMILY,
            0x00d4_6f80,
            hk_class_get_declared_member(e, this, index)
        );
        let member_name = e.mem.u32(member);
        if e.call(STR_CMP, &args![member_name, name]).i32() == 0 {
            return member;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6f70,
                super::fields::hk_class_get_num_declared_members(e, this)
            )
        {
            return 0;
        }
    }
}

// Typed from 00d46fe0
/// `hkClass::getMemberByName` (Xbox PDB; `this` = a class record, then `name`, `RET 4`): the
/// first member record of the whole chain (parents first) whose name equals `name` under
/// `hkString::strCmp`, or 0.
pub fn hk_class_get_member_by_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(FAMILY, 0x00d4_6f00, hk_class_get_num_members(e, this)) <= 0 {
        return 0;
    }
    loop {
        let member = typed_call!(FAMILY, 0x00d4_6f20, hk_class_get_member(e, this, index));
        let member_name = e.mem.u32(member);
        if e.call(STR_CMP, &args![member_name, name]).i32() == 0 {
            return member;
        }
        index = index.wrapping_add(1);
        if index >= typed_call!(FAMILY, 0x00d4_6f00, hk_class_get_num_members(e, this)) {
            return 0;
        }
    }
}

// Typed from 00d47030
/// `hkClass::getMemberIndexByName` (Xbox PDB; `this` = a class record, then `name`, `RET 4`):
/// the index over the whole chain of the first member whose name equals `name`, or -1.
pub fn hk_class_get_member_index_by_name(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let mut index = 0i32;
    if typed_call!(FAMILY, 0x00d4_6f00, hk_class_get_num_members(e, this)) <= 0 {
        return -1;
    }
    loop {
        let member = typed_call!(FAMILY, 0x00d4_6f20, hk_class_get_member(e, this, index));
        let member_name = e.mem.u32(member);
        if e.call(STR_CMP, &args![member_name, name]).i32() == 0 {
            return index;
        }
        index = index.wrapping_add(1);
        if index >= typed_call!(FAMILY, 0x00d4_6f00, hk_class_get_num_members(e, this)) {
            return -1;
        }
    }
}

// Typed from 00d47080
/// `hkClass::getDeclaredMemberIndexByName` (Xbox PDB; `this` = a class record, then `name`,
/// `RET 4`): the index among the class's own members of the first one whose name equals
/// `name`, or -1.
pub fn hk_class_get_declared_member_index_by_name(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6f70,
        super::fields::hk_class_get_num_declared_members(e, this)
    ) <= 0
    {
        return -1;
    }
    loop {
        let member = typed_call!(
            FAMILY,
            0x00d4_6f80,
            hk_class_get_declared_member(e, this, index)
        );
        let member_name = e.mem.u32(member);
        if e.call(STR_CMP, &args![member_name, name]).i32() == 0 {
            return index;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6f70,
                super::fields::hk_class_get_num_declared_members(e, this)
            )
        {
            return -1;
        }
    }
}

// Typed from 00d470e0
/// No map name (`this` = a class record, then `size`, `RET 4`): stores `size` as the class's
/// object size (`+8`), the setter of [`hk_class_get_object_size`].
pub fn set_object_size(e: &mut Engine, this: Ptr, size: i32) {
    e.mem.set_i32(this.addr() + 8, size);
}

// Typed from 00d470f0
/// `hkClass::hasVtable` (Xbox PDB; `this` = a class record, then `out`, `RET 4`): stores at the
/// byte `out` whether the topmost class of the parent chain has a non-zero word at `+0xC`.
/// Answers `out`.
pub fn hk_class_has_vtable(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let mut top = this.addr();
    let mut parent = typed_call!(
        FAMILY,
        0x00d4_6d50,
        super::fields::hk_class_get_parent(e, this)
    );
    while parent != 0 {
        top = parent;
        parent = typed_call!(
            FAMILY,
            0x00d4_6d50,
            super::fields::hk_class_get_parent(e, Ptr::new(top))
        );
    }
    let flag = e.mem.u32(top + 0xc) != 0;
    e.mem.set_u8(out.addr(), u8::from(flag));
    out.addr()
}

// Typed from 00d47130
/// `hkClass::retrieveMember` (Xbox PDB; `this` = a class record, then `(index, out_default,
/// out_member)`, `RET 0xC`): finds the class of the chain that holds member `index` (parents
/// first) and, when it has a default-offset table (`+0x20`) whose entry for the member is not
/// negative, stores the default's address (table start plus the entry) at `out_default` and
/// the member record's address at `out_member` and answers 0. Answers 1 otherwise.
pub fn hk_class_retrieve_member(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    out_default: Ptr,
    out_member: Ptr,
) -> u32 {
    let total = typed_call!(FAMILY, 0x00d4_6f00, hk_class_get_num_members(e, this));
    let mut rest = index.wrapping_sub(total);
    let mut class = this.addr();
    if class == 0 {
        return 1;
    }
    loop {
        rest = rest.wrapping_add(e.mem.i32(class + 0x1c));
        if rest >= 0 {
            break;
        }
        class = e.mem.u32(class + 4);
        if class == 0 {
            return 1;
        }
    }
    let defaults = e.mem.u32(class + 0x20);
    if defaults == 0 {
        return 1;
    }
    let offset = e
        .mem
        .i32(defaults.wrapping_add((rest as u32).wrapping_mul(4)));
    if offset < 0 {
        return 1;
    }
    e.mem
        .set_u32(out_default.addr(), defaults.wrapping_add(offset as u32));
    let members = e.mem.u32(class + 0x18);
    e.mem.set_u32(
        out_member.addr(),
        members.wrapping_add((rest as u32).wrapping_mul(0x18)),
    );
    0
}

// Typed from 00d471c0
/// `hkClass::getDefault` (Xbox PDB; `this` = a class record, then `(index, writer)`, `RET 8`):
/// looks the member up with [`hk_class_retrieve_member`]; when that fails answers 1. Otherwise
/// asks `hkClassMember::getSizeInBytes` (`00d86980`) for the member and calls the writer's
/// virtual method at slot `0x10` with the default's address and that size, and answers 0.
pub fn hk_class_get_default(e: &mut Engine, this: Ptr, index: i32, writer: Ptr) -> u32 {
    // The two out words live on the frame (the exe keeps the second in its argument slot).
    e.with_stack(8, |e, frame| {
        let default_slot = frame;
        let member_slot = frame.byte_add(4);
        let failed = typed_call!(
            FAMILY,
            0x00d4_7130,
            hk_class_retrieve_member(e, this, index, default_slot, member_slot)
        );
        if failed != 0 {
            return failed;
        }
        let member = e.mem.u32(member_slot.addr());
        let default_address = e.mem.u32(default_slot.addr());
        let size = e.call(MEMBER_GET_SIZE_IN_BYTES, &args![member]).u32();
        e.vcall(writer.addr(), 0x10, &args![default_address, size]);
        0
    })
}

// Typed from 00d47260
/// `hkClass::getAttribute` (Xbox PDB; `this` = a class record, then `name`, `RET 4`): the
/// class's attribute list (`+0x24`) searched with [`hk_custom_attributes_get_attribute`]; 0
/// when the class has none.
pub fn hk_class_get_attribute(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let attributes = e.mem.u32(this.addr() + 0x24);
    if attributes == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00d4_6cf0,
        hk_custom_attributes_get_attribute(e, Ptr::new(attributes), name)
    )
}

// Typed from 00d47280
/// `hkClass::getFlags` (Xbox PDB): the address of the flags word inside the record
/// (`this + 0x28`).
pub fn hk_class_get_flags(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr() + 0x28
}

// Typed from 00d47300
/// No map name (`this` = a class record, then `name`, `RET 4`): the first of the class's own
/// enum records ([`declared_enum_at`], counted by [`super::fields::hkclass_read_count_20`]) whose name (its first word)
/// equals `name` under `hkString::strCmp`, or 0.
pub fn declared_enum_named(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6ef0,
        super::fields::hkclass_read_count_20(e, this)
    ) <= 0
    {
        return 0;
    }
    loop {
        let record = typed_call!(FAMILY, 0x00d4_6ee0, declared_enum_at(e, this, index));
        let record_name = e.mem.u32(record);
        if e.call(STR_CMP, &args![record_name, name]).i32() == 0 {
            return record;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6ef0,
                super::fields::hkclass_read_count_20(e, this)
            )
        {
            return 0;
        }
    }
}

// Typed from 00d47490
/// `hkClass::writeSignature` (Xbox PDB; `this` = a class record, then `stream`, `RET 4`):
/// feeds the class's description to `stream` through a local `hkOArchive` over it (the byte
/// flag handed to the archive constructor is the low byte of the word `this & 0xFFFFFF00`,
/// so 0): the word at `+0xC`; every enum record (`+0x10`, `+0x14` of them) through
/// `hkClassEnum::writeSignature`; the enum count; for each declared member (`+0x18`, `+0x1C`
/// of them): the signatures of the member's class and of its parents (unless the class
/// pointer is 0 or the member's type or subtype is 0x14), the member's enum, the member's
/// name (`writeRaw` of `strLen` bytes), the type, a second byte, an optional third byte, and
/// two words made of the flags, the c-array size and the offset; then the member count. A
/// member of type 0x18 or 0x1F gets its flags xor-ed with eight times the size of its
/// subtype's type properties and a second byte of 0; a flags bit 0x400 is cleared, the type
/// byte becomes 0x13, the old second byte moves to the optional third byte and the old type
/// becomes the second byte.
pub fn hk_class_write_signature(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    e.with_stack(0x10, |e, archive| {
        e.call(OARCHIVE_CONSTRUCT, &args![archive, stream, t & 0xffff_ff00]);
        let word = e.mem.u32(t + 0xc);
        e.call(OARCHIVE_WRITE32, &args![archive, word]);
        let mut index = 0i32;
        if e.mem.i32(t + 0x14) > 0 {
            loop {
                let enums = e.mem.u32(t + 0x10);
                let record = enums.wrapping_add((index as u32).wrapping_mul(0x14));
                e.call(CLASS_ENUM_WRITE_SIGNATURE, &args![record, stream]);
                index += 1;
                if index >= e.mem.i32(t + 0x14) {
                    break;
                }
            }
        }
        let enum_count = e.mem.u32(t + 0x14);
        e.call(OARCHIVE_WRITE32, &args![archive, enum_count]);
        let mut member_index = 0i32;
        if e.mem.i32(t + 0x1c) > 0 {
            let mut offset = 0u32;
            loop {
                let member = e.mem.u32(t + 0x18).wrapping_add(offset);
                let name = e.mem.u32(member);
                let member_class = e.mem.u32(member + 4);
                let enum_record = e.mem.u32(member + 8);
                let type_word = e.mem.u32(member + 0xc);

                let mut flags = e.mem.u16(member + 0x10);
                let offset_field = e.mem.u16(member + 0x12);
                let array_size = e.mem.u16(member + 0xe);
                let mut type_byte = type_word.to_le_bytes()[0];
                let mut second = if type_byte == 0x18 || type_byte == 0x1f {
                    let subtype = (type_word >> 8) & 0xff;
                    let properties = e.call(MEMBER_TYPE_PROPERTIES, &args![subtype]).u32();
                    let size = e.mem.u16(properties + 8);
                    flags ^= size.wrapping_mul(8);
                    0
                } else {
                    type_word.to_le_bytes()[1]
                };
                let mut third = 0u32;
                if flags & 0x400 != 0 {
                    flags ^= 0x400;
                    if second != 0 {
                        third = u32::from(second);
                    }
                    second = type_byte;
                    type_byte = 0x13;
                }
                if member_class != 0
                    && e.mem.u8(member + 0xc) != 0x14
                    && e.mem.u8(member + 0xd) != 0x14
                {
                    let mut class = typed_call!(
                        FAMILY,
                        0x00d8_6920,
                        super::fields::hk_class_member_get_class(e, Ptr::new(member))
                    );
                    while class != 0 {
                        typed_call!(
                            FAMILY,
                            0x00d4_7490,
                            hk_class_write_signature(e, Ptr::new(class), stream)
                        );
                        class = typed_call!(
                            FAMILY,
                            0x00d4_6d50,
                            super::fields::hk_class_get_parent(e, Ptr::new(class))
                        );
                    }
                }
                if enum_record != 0 {
                    let enum_record = typed_call!(
                        FAMILY,
                        0x00d8_6930,
                        super::fields::hkclassmember_read_field_8(e, Ptr::new(member))
                    );
                    e.call(CLASS_ENUM_WRITE_SIGNATURE, &args![enum_record, stream]);
                }
                let length = e.call(STR_LEN, &args![name]).u32();
                e.call(OARCHIVE_WRITE_RAW, &args![archive, name, length]);
                e.call(OARCHIVE_WRITE16, &args![archive, u32::from(type_byte)]);
                e.call(OARCHIVE_WRITE16, &args![archive, u32::from(second)]);
                if third != 0 {
                    e.call(OARCHIVE_WRITE16, &args![archive, third]);
                }
                let size_and_flags = u32::from(array_size) | (u32::from(flags) << 16);
                e.call(OARCHIVE_WRITE16, &args![archive, size_and_flags]);
                let flags_and_offset = u32::from(flags) | (u32::from(offset_field) << 16);
                e.call(OARCHIVE_WRITE16, &args![archive, flags_and_offset]);
                offset = offset.wrapping_add(0x18);
                member_index += 1;
                if member_index >= e.mem.i32(t + 0x1c) {
                    break;
                }
            }
        }
        let member_count = e.mem.u32(t + 0x1c);
        e.call(OARCHIVE_WRITE32, &args![archive, member_count]);
        e.call(OARCHIVE_DESTRUCT, &args![archive]);
    });
}

// Typed from 00d47690
/// `hkClass::getSignature` (Xbox PDB; `this` = a class record, then `flag`, `RET 4`): feeds
/// the class's description ([`hk_class_write_signature`]) into a local `hkCrc32StreamWriter`
/// started at 0, then, while bit 0 of `flag` is clear, the descriptions of its parents one
/// after the other; answers the checksum.
pub fn hk_class_get_signature(e: &mut Engine, this: Ptr, flag: u32) -> u32 {
    e.with_stack(0xc, |e, writer| {
        e.call(CRC_WRITER_CONSTRUCT, &args![writer, 0u32]);
        let continue_to_parents = flag & 1 == 0;
        let mut class = this;
        while !class.is_null() {
            typed_call!(
                FAMILY,
                0x00d4_7490,
                hk_class_write_signature(e, class, writer.addr())
            );
            if !continue_to_parents {
                break;
            }
            class = Ptr::new(typed_call!(
                FAMILY,
                0x00d4_6d50,
                super::fields::hk_class_get_parent(e, class)
            ));
        }
        e.call(CRC_WRITER_GET_CRC, &args![writer]).u32()
    })
}
