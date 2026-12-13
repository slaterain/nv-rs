use super::layouts::{BhkPrismaticConstraint, PrismaticCinfo};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn construct_cinfo(e: &mut Engine, block: u32) {
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block + 8, 1);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    e.mem.set_u32(block, CINFO_VTABLE);
}
const CINFO_VTABLE: u32 = 0x010c_9d60;
const BASE_INIT: u32 = 0x00c8_9dd0;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_CONSTRUCT: u32 = 0x00d4_fe80;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
fn copy_aligned_vector(e: &mut Engine, from: u32, to: u32) {
    assert_eq!(
        from & 0xf,
        0,
        "MOVAPS source {from:#010x} is not 16-byte aligned"
    );
    assert_eq!(
        to & 0xf,
        0,
        "MOVAPS destination {to:#010x} is not 16-byte aligned"
    );
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn havok_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_SET_CINFO: u32 = 0x00c8_9c80;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CINFO_READ_MOTOR: u32 = 0x00c8_a330;
const SWAP_TWELVE_WORDS: u32 = 0x00c8_cdb0;
fn swap_four_words(e: &mut Engine, address: u32) {
    for word in 0..4 {
        let value = e.mem.u32(address + 4 * word);
        e.mem.set_u32(address + 4 * word, value.swap_bytes());
    }
}
fn transfer(e: &mut Engine, stream: u32, input: bool, address: u32, size: u32, raw: bool) {
    let (io_pointer, slot) = if input { (0x24c, 8) } else { (0x250, 0xc) };
    let io = e.mem.u32(stream + io_pointer);
    let function = e.mem.u32(io + slot);
    let transferred = if raw {
        e.call(function, &args![io, address, size, 0u32, 0u32])
            .u32()
    } else {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), size);
            e.call(function, &args![io, address, size, cell, 1u32])
                .u32()
        })
    };
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(transferred));
}
// Typed from 00cc7590
pub fn initialises_the_cinfo_block(
    e: &mut Engine,
    this: Ptr<PrismaticCinfo>,
) -> Ptr<PrismaticCinfo> {
    construct_cinfo(e, this.addr());
    this
}

// Typed from 00cc75b0
pub fn bhk_prismatic_constraint_init(
    e: &mut Engine,
    this: Ptr<BhkPrismaticConstraint>,
    argument: Ptr,
) {
    e.call(BASE_INIT, &args![this, argument]);
    let havok = if this.is_null() {
        0
    } else {
        e.get(this, BhkPrismaticConstraint::phkObject).addr()
    };
    let data = if havok != 0 {
        e.mem.u32(havok + 0xc)
    } else {
        let info = e.mem.u32(this.addr() + 0xc);
        if info == 0 {
            return;
        }
        e.mem.u32(info)
    };
    if data == 0 {
        return;
    }
    // FLDZ; FCOMP: skipped only when the float equals 0.0.
    let limit = e.mem.f32(data + 0xb4);
    if limit != 0.0 {
        let havok = e.get(this, BhkPrismaticConstraint::phkObject).addr();
        if havok != 0 {
            e.mem.set_u8(havok + 0x1d, 1);
        }
    }
}

// Typed from 00cc7600
pub fn bhk_prismatic_constraint_clone_data(
    e: &mut Engine,
    this: Ptr<PrismaticCinfo>,
    data: Ptr,
    process: Ptr,
) {
    let (word, saved) = enter_context(e);
    let source = e.get(this, PrismaticCinfo::data).addr();
    let mut target = data.addr();
    if target == 0 {
        let allocator = havok_allocator(e);
        let block = e.vcall(allocator, 4, &args![0xd0u32]).u32();
        e.mem.set_u16(block + 4, 0xd0);
        target = e.call(DATA_CONSTRUCT, &args![block]).u32();
    }
    for offset in (0x20..0xa0).step_by(0x10) {
        copy_aligned_vector(e, source + offset, target + offset);
    }
    for offset in [0xccu32, 0xc8, 0xb4] {
        let value = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(target + offset, value);
    }
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    if scale != 1.0 {
        for offset in [0x50u32, 0x90] {
            for lane in 0..4 {
                let address = target + offset + 4 * lane;
                let value = e.mem.f32(address);
                e.mem.set_f32(address, scale * value);
            }
        }
        for offset in [0xc8u32, 0xcc] {
            let value = e.mem.f32(target + offset);
            e.mem.set_f32(target + offset, scale * value);
        }
    }
    let motor_holder = e.mem.u32(source + 0xac);
    if motor_holder != 0 {
        let motor = e.vcall(motor_holder, 0xc, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00d4_f850,
            crate::havok::sdk::hkpprismaticconstraintdata::prismatic_set_motor(
                e,
                Ptr::new(target),
                Ptr::new(motor)
            )
        );
        e.call(HAVOK_RELEASE, &args![motor]);
        let byte = e.mem.u8(source + 0xa2);
        e.mem.set_u8(target + 0xa2, byte);
    }
    e.call(CINFO_CLONE_DATA, &args![this, target, process]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc77e0
pub fn bhk_prismatic_constraint_create_data(e: &mut Engine, this: Ptr<PrismaticCinfo>) -> u32 {
    let (word, saved) = enter_context(e);
    if e.get(this, PrismaticCinfo::data).is_null() {
        let allocator = havok_allocator(e);
        let block = e.vcall(allocator, 4, &args![0xd0u32]).u32();
        e.mem.set_u16(block + 4, 0xd0);
        let data = e.call(DATA_CONSTRUCT, &args![block]).u32();
        e.set(this, PrismaticCinfo::data, Ptr::new(data));
    }
    e.mem.set_u32(word, saved);
    0xd0
}

// Typed from 00cc7970
pub fn bhk_prismatic_constraint_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkPrismaticConstraint>,
    created: Ptr,
) -> Ptr {
    let (word, saved) = enter_context(e);
    let empty = e.get(this, BhkPrismaticConstraint::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let info = if block == 0 {
            0
        } else {
            construct_cinfo(e, block);
            block + 4
        };
        e.set(this, BhkPrismaticConstraint::pInfo, Ptr::new(info));
        if !e.get(this, BhkPrismaticConstraint::phkObject).is_null() {
            let argument = if info == 0 { 0 } else { info - 4 };
            e.call(BASE_SET_CINFO, &args![this, argument]);
        }
    }
    let info = e.get(this, BhkPrismaticConstraint::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cc7a40
pub fn bhk_prismatic_constraint_load_binary(
    e: &mut Engine,
    this: Ptr<PrismaticCinfo>,
    stream: Ptr,
) {
    let stream_addr = stream.addr();
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.get(this, PrismaticCinfo::data).addr();
    transfer(e, stream_addr, true, data + 0x20, 0x40, true);
    transfer(e, stream_addr, true, data + 0x60, 0x40, true);
    transfer(e, stream_addr, true, data + 0xc8, 4, false);
    transfer(e, stream_addr, true, data + 0xcc, 4, false);
    transfer(e, stream_addr, true, data + 0xb4, 4, false);
    if e.mem.u8(stream_addr + 0x1e5) != 1 {
        swap_four_words(e, data + 0x50);
        e.call(SWAP_TWELVE_WORDS, &args![data + 0x20]);
        swap_four_words(e, data + 0x90);
        e.call(SWAP_TWELVE_WORDS, &args![data + 0x60]);
    }
    if e.mem.u32(stream_addr + 4) > 0x1d {
        let motor = e.call(CINFO_READ_MOTOR, &args![this, stream]).u32();
        typed_call!(
            FAMILY,
            0x00d4_f850,
            crate::havok::sdk::hkpprismaticconstraintdata::prismatic_set_motor(
                e,
                Ptr::new(data),
                Ptr::new(motor)
            )
        );
        if motor != 0 {
            transfer(e, stream_addr, true, data + 0xa2, 1, false);
            e.call(HAVOK_RELEASE, &args![motor]);
        }
    }
}
