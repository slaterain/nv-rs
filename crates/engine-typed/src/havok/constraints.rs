//! The Havok constraints: `bhkBallAndSocketConstraint` (its destructor, cinfo scale, constructor,
//! cinfo clone and creation, clone, cinfo creation, cinfo release and cinfo binary load and save)
//! and `bhkBallSocketConstraintChain` (its cinfo viewer strings, destructor, RTTI and cinfo size,
//! deleting destructors, constructor, cinfo binary load and save, cinfo data creation, clone,
//! cinfo copy, cinfo clone, array holder releases and cinfo creation).
//!
//! **Threads.** Constraints are built and streamed on the thread that owns the world and solved
//! on the Havok threads: [`Threads::Both`] as the family. **Floats.** The cinfo scale copies go
//! through the x87 (`FLD`/`FSTP`) and multiply with the exe's SSE single-precision `MULSS`.

use engine_core::ptr::Ptr;
use engine_core::sse;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread word (`TLS + 0x2b4`) that the allocating functions set to 0x10 around their work.
const SCOPE_WORD: u32 = 0x2b4;

/// Sets the allocation-scope word to 0x10 and returns its address and old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator whose slot `+4`
/// allocates `(bytes)` and whose slot `+0x10` frees `(pointer, bytes)`.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// The game heap's allocator (`00aa13e0`, cdecl `(size)`).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
/// `MemoryManager` allocation (`00aa3e40`) and free (`00aa4060`): `this` = the manager at
/// `011f6238`.
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `bhkRefObject` constructor (`00c87c30`) and `bhkSerializable::Kill` (Xbox PDB).
const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
const KILL: u32 = 0x00c8_76a0;
/// `bhkSerializable::CloneCritLock` and `CloneCritUnlock` (Xbox PDB).
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;

// ---- bhkBallAndSocketConstraint ----

/// `bhkConstraint` functions (Xbox PDB): destructor, `CopyMembers` (`(this, clone, process)`)
/// and `CopyCinfo` (`(this, cinfo)`).
const CONSTRAINT_DESTRUCTOR: u32 = 0x00c8_9640;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
/// `hkConstraintCinfo` functions (Xbox PDB): `CloneData` (`(this, data, cinfo)`),
/// `LoadBinary` and `SaveBinary` (`(this, stream)`).
const CONSTRAINT_CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const CONSTRAINT_CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CONSTRAINT_CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
/// `hkpBallAndSocketConstraintData::hkpBallAndSocketConstraintData` (Xbox PDB; `this` = the
/// block).
const BALL_AND_SOCKET_DATA_CONSTRUCT: u32 = 0x00d5_4290;
/// Class vtable and the base-class vtable the inlined constructor stores before it, with the
/// object counters.
const VTABLE_CLASS: u32 = 0x010c_8b0c;
const VTABLE_BASE: u32 = 0x0108_febc;
const COUNT_CLASS: u32 = 0x0126_8648;
const COUNT_BASE: u32 = 0x0126_8188;
/// The vtable of the 0x14-byte block `CreateCinfo` builds.
const VTABLE_CINFO_BLOCK: u32 = 0x010c_8cc8;

/// The inlined `new bhkBallAndSocketConstraint`: a 0x10-byte block from the game heap, the
/// base constructors and the two counters; 0 when the allocation fails.
fn construct_constraint(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    e.call(REF_OBJECT_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE_BASE);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_BASE);
    e.mem.set_u32(object, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    object
}

/// A 0x50-byte `hkpBallAndSocketConstraintData` from the Havok allocator (memory-size word at
/// `+4` = 0x50), constructed by `00d54290`.
fn new_constraint_data(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block + 4, 0x50);
    e.call(BALL_AND_SOCKET_DATA_CONSTRUCT, &args![block]).u32()
}

// Typed from 00cc9640
/// `bhkBallAndSocketConstraint::~bhkBallAndSocketConstraint` (Xbox PDB): stores the class
/// vtable, runs `Kill` (`00c876a0`), decrements the class counter and runs the
/// `bhkConstraint` destructor (`00c89640`).
pub fn bhk_ball_and_socket_constraint_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    e.call(KILL, &args![this]);
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCTOR, &args![this]);
}

// Typed from 00cc96b0
/// `hkBallAndSocketConstraintCinfo::ApplyScale` (Xbox PDB), cdecl `(scale, cinfo)` with the
/// scale as a float word: when `cinfo` is not 0 and the scale is not equal to 1.0 (a NaN
/// scale is not equal), multiplies the two vectors of four floats at `cinfo + 0x20` and
/// `cinfo + 0x30` by the scale. The exe uses aligned 16-byte loads and stores.
pub fn hk_ball_and_socket_constraint_cinfo_apply_scale(e: &mut Engine, scale: u32, cinfo: Ptr) {
    if cinfo.addr() == 0 {
        return;
    }
    let scale = f32::from_bits(scale);
    if scale == 1.0 {
        return;
    }
    for lane in 0..8u32 {
        let address = cinfo.addr() + 0x20 + 4 * lane;
        let value = e.mem.f32(address);
        e.mem.set_f32(address, sse::mul(scale, value));
    }
}

// Typed from 00cc9700
/// Unnamed (cdecl, no arguments): `new bhkBallAndSocketConstraint`, 0 when the heap returns 0.
pub fn fn_00cc9700(e: &mut Engine) -> u32 {
    construct_constraint(e)
}

// Typed from 00cc9790
/// `hkBallAndSocketConstraintCinfo::CloneData` (Xbox PDB) with the allocation scope word set
/// to 0x10: `data` is the destination (a new 0x50-byte `hkpBallAndSocketConstraintData`,
/// `00d54290`, when it is 0); copies the two vectors at `+0x20` and `+0x30` of the data
/// block held at `this + 4` into it, scales them by the float at `info + 0x10`
/// (`FLD`/`FSTP` copy; [`hk_ball_and_socket_constraint_cinfo_apply_scale`] unless it equals
/// 1.0) and answers what `hkConstraintCinfo::CloneData` (`00c8a1b0`) answers on
/// `(this, data, info)`.
pub fn hk_ball_and_socket_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    info: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let destination = if data.addr() == 0 {
        new_constraint_data(e)
    } else {
        data.addr()
    };
    for offset in (0x20..0x40u32).step_by(4) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, value);
    }
    let scale = x87_quiet(e.mem.f32(info.addr() + 0x10));
    if scale != 1.0 {
        typed_call!(
            FAMILY,
            0x00cc_96b0,
            hk_ball_and_socket_constraint_cinfo_apply_scale(
                e,
                scale.to_bits(),
                Ptr::new(destination)
            )
        );
    }
    let answer = e
        .call(CONSTRAINT_CINFO_CLONE_DATA, &args![this, destination, info])
        .u32();
    e.mem.set_u32(word, saved);
    answer
}

// Typed from 00cc9890
/// `hkBallAndSocketConstraintCinfo::CreateData` (Xbox PDB) with the allocation scope word set
/// to 0x10: when `this + 4` is 0, builds a 0x50-byte `hkpBallAndSocketConstraintData`
/// (`00d54290`) there. Answers 0x50.
pub fn hk_ball_and_socket_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let data = new_constraint_data(e);
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    0x50
}

// Typed from 00cc9940
/// `bhkBallAndSocketConstraint::CreateClone` (Xbox PDB) with the allocation scope word set to
/// 0x10 and the clone lock held (`00c876f0`, `00c87700`): builds a new
/// `bhkBallAndSocketConstraint` and runs `bhkConstraint::CopyMembers` (`00c89730`) on
/// `(this, clone, process)` (with 0 when the allocation failed). Answers the clone.
pub fn bhk_ball_and_socket_constraint_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let clone = construct_constraint(e);
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc9a20
/// `bhkBallAndSocketConstraint::CreateCinfo` (Xbox PDB), with the allocation scope word set
/// to 0x10: stores in the byte at `created` whether the cinfo at `+0xC` was missing; then
/// builds it: a 0x14-byte block from the memory manager (`00aa3e40`) whose `+8` is 1, `+0xC`
/// and `+0x10` are 0, vtable is `010c8cc8` and whose `+4` is 0, the cinfo being the address
/// `block + 4` (0 when the manager answers 0), stored at `+0xC` and, when `+8` is not 0,
/// filled by `bhkConstraint::CopyCinfo` (`00c89c80`) given the block (0 for no cinfo).
/// Answers the cinfo.
pub fn bhk_ball_and_socket_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO_BLOCK);
            e.mem.set_u32(block + 4, 0);
            block + 4
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            let argument = if cinfo == 0 { 0 } else { cinfo - 4 };
            e.call(CONSTRAINT_COPY_CINFO, &args![this, argument]);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00cc9af0
/// Unnamed (virtual slot 0xA4, `(this, flag)` with a byte flag), with the allocation scope
/// word set to 0x10: when the low byte of `flag` is not 0, runs virtual slot 0 (the scalar
/// deleting destructor, argument 1) of the cinfo block (`[this + 0xC] - 4`, unless the
/// cinfo is 0) and clears `+0xC`.
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn fn_00cc9af0(e: &mut Engine, this: Ptr, flag: u32) {
    let (word, saved) = enter_scope(e);
    if flag as u8 != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        if cinfo != 0 && cinfo != 4 {
            e.vcall(cinfo - 4, 0, &args![1u32]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc9b80
/// `hkBallAndSocketConstraintCinfo::LoadBinary` (Xbox PDB): `hkConstraintCinfo::LoadBinary`
/// (`00c8a230`) on `(this, stream)`, then reads the two vectors of 16 bytes at `+0x20` and
/// `+0x30` of the data block at `this + 4` through the read function of the stream's file
/// (`[stream + 0x24C]`, function at `+8`, `(file, destination, 0x10, &0x10, 1)`), adding
/// each count to the file position at `+4`.
pub fn hk_ball_and_socket_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(CONSTRAINT_CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for offset in [0x20u32, 0x30] {
        let file = e.mem.u32(stream.addr() + 0x24c);
        let read = e.mem.u32(file + 8);
        let count = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), 0x10);
            e.call(read, &args![file, data + offset, 0x10u32, size, 1u32])
                .u32()
        });
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(count));
    }
}

// Typed from 00cc9bf0
/// `hkBallAndSocketConstraintCinfo::SaveBinary` (Xbox PDB): `hkConstraintCinfo::SaveBinary`
/// (`00c8a280`) on `(this, stream)`, then writes the two vectors of 16 bytes at `+0x20` and
/// `+0x30` of the data block at `this + 4` through the write function of the stream's file
/// (`[stream + 0x250]`, function at `+0xC`, `(file, source, 0x10, &0x10, 1)`), adding each
/// count to the file position at `+4`.
pub fn hk_ball_and_socket_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(CONSTRAINT_CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for offset in [0x20u32, 0x30] {
        let file = e.mem.u32(stream.addr() + 0x250);
        let write = e.mem.u32(file + 0xc);
        let count = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), 0x10);
            e.call(write, &args![file, data + offset, 0x10u32, size, 1u32])
                .u32()
        });
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(count));
    }
}

// ---- bhkBallSocketConstraintChain ----

/// `bhkConstraintChain` functions (Xbox PDB): destructor, `CopyCinfo` (`(this, cinfo)`),
/// `CopyMembers` (`(this, clone, process)`) and, unnamed, the cinfo save (`(this, stream)`).
const CHAIN_DESTRUCTOR: u32 = 0x00d5_3220;
const CHAIN_COPY_CINFO: u32 = 0x00d5_3900;
const CHAIN_COPY_MEMBERS: u32 = 0x00d5_3a80;
const CHAIN_CINFO_SAVE_BINARY: u32 = 0x00d5_3360;
/// `hkConstraintChainCinfo::LoadBinary` (Xbox PDB, `(this, stream)`).
const CHAIN_CINFO_LOAD_BINARY: u32 = 0x00d5_3200;
/// `hkpBallSocketChainData` (Havok SDK): the constructor (`this` = the block) and the unnamed
/// `00d53d30` that adds a pair of constraint vectors (`this`, `(first, second)`).
const CHAIN_DATA_CONSTRUCT: u32 = 0x00d5_3d90;
const CHAIN_DATA_ADD_PAIR: u32 = 0x00d5_3d30;
/// `bhkStream::LoadBinary` / `bhkStream::SaveBinary` (Xbox PDB): `(stream, array)` of 16-byte
/// vectors, cdecl.
const STREAM_LOAD_VECTORS: u32 = 0x00cf_0f40;
const STREAM_SAVE_VECTORS: u32 = 0x00cf_0cf0;
/// `hkArrayUtil::_reserve` (Xbox PDB): cdecl `(allocator, array, capacity, element size)`.
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// `hkConstraintCinfo::CloneData` (Xbox PDB): `(this, data, cinfo)`.
const CHAIN_CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
/// `hkConstraintCinfo::SetData` (Xbox PDB): `(this, data)`.
const CONSTRAINT_CINFO_SET_DATA: u32 = 0x00c8_9ac0;
/// The jump chain `00cc5080` -> `00c8a560` that `GetViewerStrings` goes through.
const VIEWER_STRINGS_TARGET: u32 = 0x00cc_5080;
/// Class vtable and the two base-class vtables the inlined constructor stores before it, with
/// the object counters.
const VTABLE_CHAIN_CLASS: u32 = 0x010c_a06c;
const VTABLE_CHAIN: u32 = 0x010c_a14c;
const VTABLE_CHAIN_BASE: u32 = 0x0108_febc;
const COUNT_CHAIN_CLASS: u32 = 0x0126_863c;
const COUNT_CHAIN: u32 = 0x0126_8f80;
const COUNT_CHAIN_BASE: u32 = 0x0126_8188;
/// The vtable of the cinfo block `CreateCinfo` builds and the vtable the array holder takes
/// when its arrays are freed.
const VTABLE_CHAIN_CINFO_BLOCK: u32 = 0x010c_a22c;
const VTABLE_ARRAY_HOLDER: u32 = 0x0108_ffb4;
/// Capacity words carry flags in the top two bits; this is the empty, unowned value.
const EMPTY_CAPACITY: u32 = 0x8000_0000;

/// The inlined `new bhkBallSocketConstraintChain`: a 0x10-byte block from the game heap, the
/// base constructors and the three counters; 0 when the allocation fails.
fn construct_chain(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    e.call(REF_OBJECT_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE_CHAIN_BASE);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_CHAIN_BASE);
    e.mem.set_u32(object, VTABLE_CHAIN);
    count_up(e, COUNT_CHAIN);
    e.mem.set_u32(object, VTABLE_CHAIN_CLASS);
    count_up(e, COUNT_CHAIN_CLASS);
    object
}

/// A 0x34-byte `hkpBallSocketChainData` from the Havok allocator (memory-size word at `+4` =
/// 0x34), constructed by `00d53d90`.
fn new_chain_data(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x34u32]).u32();
    e.mem.set_u16(block + 4, 0x34);
    e.call(CHAIN_DATA_CONSTRUCT, &args![block]).u32()
}

/// Grows the array at `array` (data, size, capacity-with-flags) to hold `wanted` elements of
/// `element_size` bytes when its capacity (the low 30 bits of the word at `+8`) is smaller:
/// twice the capacity, or `wanted` when that is not smaller (signed comparisons).
fn reserve_elements(e: &mut Engine, array: u32, wanted: u32, element_size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if (wanted as i32) < (doubled as i32) {
            doubled
        } else {
            wanted
        };
        e.call(
            ARRAY_RESERVE,
            &args![allocator, array, new_capacity, element_size],
        );
    }
}

/// One stream transfer: calls the function at `+function` of the file at `[stream + file_slot]`
/// (`(file, buffer, size, &size, 1)`) and adds the count it answers to the file position at
/// `+4`.
fn transfer(e: &mut Engine, stream: u32, file_slot: u32, function: u32, buffer: u32, size: u32) {
    let file = e.mem.u32(stream + file_slot);
    let routine = e.mem.u32(file + function);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.call(routine, &args![file, buffer, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(count));
}

/// The four words of the chain data that the stream carries after the constraint pairs.
const CHAIN_DATA_WORDS: [u32; 4] = [0x28, 0x24, 0x2c, 0x30];

// Typed from 00cc8cd0
/// `hkBallSocketChainCinfo::GetViewerStrings` (Xbox PDB): a jump to `00cc5080` (which jumps
/// on to `00c8a560`); the words of `(this, strings)` and the answer pass through.
pub fn hk_ball_socket_chain_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) -> u32 {
    e.call(VIEWER_STRINGS_TARGET, &args![this, strings]).u32()
}

// Typed from 00cc8ce0
/// `bhkBallSocketConstraintChain::~bhkBallSocketConstraintChain` (Xbox PDB): stores the class
/// vtable, runs `Kill` (`00c876a0`), decrements the class counter and runs the
/// `bhkConstraintChain` destructor (`00d53220`).
pub fn bhk_ball_socket_constraint_chain_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CHAIN_CLASS);
    e.call(KILL, &args![this]);
    let count: u32 = e.global(COUNT_CHAIN_CLASS);
    e.set_global(COUNT_CHAIN_CLASS, count.wrapping_sub(1));
    e.call(CHAIN_DESTRUCTOR, &args![this]);
}

// Typed from 00cc8d50
/// `bhkBallSocketConstraintChain::GetRTTI` (Xbox PDB): takes no arguments and returns the
/// constant 0x0126_8640.
pub fn bhk_ball_socket_constraint_chain_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8640
}

// Typed from 00cc8d60
/// `bhkBallSocketConstraintChain::QCinfoSize` (Xbox PDB): takes no stack words and returns
/// 0x2c.
pub fn bhk_ball_socket_constraint_chain_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x2c
}

// Typed from 00cc8d70
/// `bhkConstraintChain::GetRTTI` (Xbox PDB): takes no arguments and returns the constant
/// 0x0126_8f84.
pub fn bhk_constraint_chain_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8f84
}

// Typed from 00cc8d80
/// `bhkConstraintChain::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00d53220`, then the sized delete (`00aa1460`, `(this, size)`) of 0x10 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn bhk_constraint_chain_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    e.call(CHAIN_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00cc8da0
/// `bhkBallSocketConstraintChain::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// body at `00cc8ce0`, then the sized delete (`00aa1460`, `(this, size)`) of 0x10 bytes when
/// bit 0 of `flags` is set. Answers `this`.
pub fn bhk_ball_socket_constraint_chain_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(
        FAMILY,
        0x00cc_8ce0,
        bhk_ball_socket_constraint_chain_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00cc8dc0
/// Unnamed (cdecl, no arguments): `new bhkBallSocketConstraintChain`, 0 when the heap
/// returns 0.
pub fn fn_00cc8dc0(e: &mut Engine) -> u32 {
    construct_chain(e)
}

// Typed from 00cc8e60
/// `hkBallSocketChainCinfo::LoadBinary` (Xbox PDB): runs virtual slot 0x10 (`CreateData`),
/// has `bhkStream::LoadBinary` (`00cf0f40`, cdecl `(stream, this + 0x20)`) fill the array of
/// vectors at `+0x20`, hands each consecutive pair of its elements (`+0x24` is the size,
/// elements are 16 bytes) to `00d53d30` of the data block at `this + 4`, reads four words
/// of the data block (`+0x28`, `+0x24`, `+0x2C`, `+0x30`) through the read function of the
/// stream's file (`[stream + 0x24C]`, function at `+8`, `(file, destination, 4, &4, 1)`,
/// the count added to the file position at `+4`) and answers what `00d53200` answers on
/// `(this, stream)`.
pub fn hk_ball_socket_chain_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let me = this.addr();
    e.vcall(me, 0x10, &args![]);
    e.call(STREAM_LOAD_VECTORS, &args![stream, me + 0x20]);
    let data = e.mem.u32(me + 4);
    if (e.mem.u32(me + 0x24) as i32) > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let first = e.mem.u32(me + 0x20).wrapping_add(offset);
            e.call(CHAIN_DATA_ADD_PAIR, &args![data, first, first + 0x10]);
            offset += 0x20;
            index += 2;
            if index >= e.mem.u32(me + 0x24) as i32 {
                break;
            }
        }
    }
    for word in CHAIN_DATA_WORDS {
        transfer(e, stream.addr(), 0x24c, 8, data + word, 4);
    }
    e.call(CHAIN_CINFO_LOAD_BINARY, &args![this, stream]).u32()
}

// Typed from 00cc8f60
/// `hkBallSocketChainCinfo::SaveBinary` (Xbox PDB): has `bhkStream::SaveBinary` (`00cf0cf0`,
/// cdecl `(stream, this + 0x20)`) write the array of vectors at `+0x20`, writes four words
/// of the data block at `this + 4` (`+0x28`, `+0x24`, `+0x2C`, `+0x30`) through the write
/// function of the stream's file (`[stream + 0x250]`, function at `+0xC`,
/// `(file, source, 4, &4, 1)`, the count added to the file position at `+4`) and answers
/// what `00d53360` answers on `(this, stream)`.
pub fn hk_ball_socket_chain_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let me = this.addr();
    let data = e.mem.u32(me + 4);
    e.call(STREAM_SAVE_VECTORS, &args![stream, me + 0x20]);
    for word in CHAIN_DATA_WORDS {
        transfer(e, stream.addr(), 0x250, 0xc, data + word, 4);
    }
    e.call(CHAIN_CINFO_SAVE_BINARY, &args![this, stream]).u32()
}

// Typed from 00cc9020
/// `hkBallSocketChainCinfo::CreateData` (Xbox PDB) with the allocation scope word set to
/// 0x10: when `this + 4` is 0, builds a 0x34-byte `hkpBallSocketChainData` (`00d53d90`)
/// there. Answers 0x34.
pub fn hk_ball_socket_chain_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let data = new_chain_data(e);
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    0x34
}

// Typed from 00cc90d0
/// `bhkBallSocketConstraintChain::CreateClone` (Xbox PDB) with the allocation scope word set
/// to 0x10 and the clone lock held (`00c876f0`, `00c87700`): builds a new
/// `bhkBallSocketConstraintChain` and runs `bhkConstraintChain::CopyMembers` (`00d53a80`) on
/// `(this, clone, process)` (with 0 when the allocation failed). Answers the clone.
pub fn bhk_ball_socket_constraint_chain_create_clone(
    e: &mut Engine,
    this: Ptr,
    process: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let clone = construct_chain(e);
    e.call(CHAIN_COPY_MEMBERS, &args![this, clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc91c0
/// `bhkBallSocketConstraintChain::CopyCinfo` (Xbox PDB): runs `bhkConstraintChain::CopyCinfo`
/// (`00d53900`) on `(this, out)`, clears `out + 0x24`, then takes the constraint data
/// (`+0xC` of the Havok constraint at `this + 8`; the exe does not test the Havok constraint
/// for 0) and copies its `count` pairs of 16-byte vectors (array at `+0x18`, 0x20-byte
/// elements, count at `+0x1C`) into the array at `out + 0x20` (data, size at `+4`, capacity
/// at `+8`), after growing it to `2 * count` elements of 16 bytes.
pub fn bhk_ball_socket_constraint_chain_copy_cinfo(e: &mut Engine, this: Ptr, out: Ptr) {
    e.call(CHAIN_COPY_CINFO, &args![this, out]);
    let constraint = if this.addr() == 0 {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let array = out.addr() + 0x20;
    e.mem.set_u32(out.addr() + 0x24, 0);
    let source = e.mem.u32(constraint + 0xc);
    let count = e.mem.u32(source + 0x1c);
    let wanted = count.wrapping_add(count);
    reserve_elements(e, array, wanted, 0x10);
    e.mem.set_u32(array + 4, wanted);
    let mut index = 0i32;
    while index < e.mem.u32(source + 0x1c) as i32 {
        let from = e.mem.u32(source + 0x18) + 0x20 * index as u32;
        let to = e.mem.u32(array) + 0x20 * index as u32;
        for lane in 0..4u32 {
            let value = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, value);
        }
        for lane in 0..4u32 {
            let value = e.mem.u32(from + 0x10 + 4 * lane);
            e.mem.set_u32(to + 0x10 + 4 * lane, value);
        }
        index += 1;
    }
}

// Typed from 00cc9270
/// `hkBallSocketChainCinfo::CloneData` (Xbox PDB) with the allocation scope word set to
/// 0x10: `data` is the destination (a new 0x34-byte `hkpBallSocketChainData`, `00d53d90`,
/// when it is 0). Copies the array of 0x20-byte elements at `+0x18` of the data block at
/// `this + 4` (count at `+0x1C`) into the array at `+0x18` of the destination (grown first),
/// scales the eight floats of every element by the float at `info + 0x10` (`FLD`/`FSTP`
/// copy) unless that equals 1.0, and answers what `hkConstraintCinfo::CloneData`
/// (`00c8a1b0`) answers on `(this, data, info)`.
pub fn hk_ball_socket_chain_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    info: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let destination = if data.addr() == 0 {
        new_chain_data(e)
    } else {
        data.addr()
    };
    let wanted = e.mem.u32(source + 0x1c);
    let array = destination + 0x18;
    reserve_elements(e, array, wanted, 0x20);
    e.mem.set_u32(array + 4, wanted);
    let count = e.mem.u32(source + 0x1c);
    let from = e.mem.u32(source + 0x18);
    let to = e.mem.u32(array);
    if (count as i32) > 0 {
        for index in 0..count {
            for lane in 0..8u32 {
                let value = e.mem.u32(from + 0x20 * index + 4 * lane);
                e.mem.set_u32(to + 0x20 * index + 4 * lane, value);
            }
        }
    }
    let scale = x87_quiet(e.mem.f32(info.addr() + 0x10));
    if scale != 1.0 {
        let mut index = 0u32;
        while (index as i32) < e.mem.u32(destination + 0x1c) as i32 {
            let element = e.mem.u32(array) + 0x20 * index;
            for lane in 0..8u32 {
                let address = element + 4 * lane;
                let value = e.mem.f32(address);
                e.mem.set_f32(address, scale * value);
            }
            index += 1;
        }
    }
    let answer = e
        .call(CHAIN_CINFO_CLONE_DATA, &args![this, destination, info])
        .u32();
    e.mem.set_u32(word, saved);
    answer
}

// Typed from 00cc9410
/// Unnamed (`this`): clears the size at `+0x18`; when the capacity word at `+0x1C` is not
/// negative, frees the array at `+0x14` (`(pointer, 4 * capacity)` through slot `+0x10` of
/// the Havok allocator); then clears `+0x14`, sets `+0x1C` to 0x80000000, stores the vtable
/// `0108ffb4` and runs `hkConstraintCinfo::SetData` (`00c89ac0`) with 0.
pub fn fn_00cc9410(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x1c);
    e.mem.set_u32(me + 0x18, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x14);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 2]);
    }
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x1c, EMPTY_CAPACITY);
    e.mem.set_u32(me, VTABLE_ARRAY_HOLDER);
    e.call(CONSTRAINT_CINFO_SET_DATA, &args![this, 0u32]);
}

// Typed from 00cc94b0
/// Unnamed (`this`): clears the size at `+0x24`; when the capacity word at `+0x28` is not
/// negative, frees the array at `+0x20` (`(pointer, 16 * capacity)` through slot `+0x10` of
/// the Havok allocator); then clears `+0x20`, sets `+0x28` to 0x80000000 and runs `00cc9410`.
pub fn fn_00cc94b0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x28);
    e.mem.set_u32(me + 0x24, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x20);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
    }
    e.mem.set_u32(me + 0x20, 0);
    e.mem.set_u32(me + 0x28, EMPTY_CAPACITY);
    typed_call!(FAMILY, 0x00cc_9410, fn_00cc9410(e, this));
}

// Typed from 00cc9540
/// `hkBallSocketChainCinfo::_scalar_deleting_destructor_` (Xbox PDB): runs `00cc94b0`, then
/// frees `this` through the memory manager (`00aa4060`, `this` = the manager at `011f6238`)
/// when bit 0 of `flags` is set. Answers `this`.
pub fn hk_ball_socket_chain_cinfo_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x00cc_94b0, fn_00cc94b0(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cc9560
/// `bhkBallSocketConstraintChain::CreateCinfo` (Xbox PDB), with the allocation scope word
/// set to 0x10: stores in the byte at `created` whether the cinfo at `+0xC` was missing; then
/// builds it: a 0x2c-byte block from the memory manager (`00aa3e40`) holding the vtable
/// `010ca22c`, `+4` = 0, `+8` = 1, `+0xC`, `+0x10`, `+0x14`, `+0x18` = 0, `+0x1C` and `+0x28`
/// = 0x80000000, `+0x20` and `+0x24` = 0; the cinfo is the address `block + 4` (0 when the
/// manager answers 0), stored at `+0xC` and, when `+8` is not 0, filled by
/// `bhkBallSocketConstraintChain::CopyCinfo` (`00cc91c0`) given the block (0 for no cinfo).
/// Answers the cinfo.
pub fn bhk_ball_socket_constraint_chain_create_cinfo(
    e: &mut Engine,
    this: Ptr,
    created: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x2cu32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block + 0x14, 0);
            e.mem.set_u32(block + 0x18, 0);
            e.mem.set_u32(block + 0x1c, EMPTY_CAPACITY);
            e.mem.set_u32(block, VTABLE_CHAIN_CINFO_BLOCK);
            e.mem.set_u32(block + 0x20, 0);
            e.mem.set_u32(block + 0x24, 0);
            e.mem.set_u32(block + 0x28, EMPTY_CAPACITY);
            block + 4
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            let argument = if cinfo == 0 { 0 } else { cinfo - 4 };
            typed_call!(
                FAMILY,
                0x00cc_91c0,
                bhk_ball_socket_constraint_chain_copy_cinfo(e, this, Ptr::new(argument))
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}
