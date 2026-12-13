//! `bhkConvexSweepShape` (`bhkconvexsweepshape.obj`): the Cinfo size, the destructor, `Init`
//! (a tail jump through virtual slot `0xBC`), the binary load, the link object, the object
//! constructor, `CreateCinfo`, the sized-delete destructor and `GetRTTI`.
//!
//! `bhkConvexSweepShape` is a `bhkShape` (0x14 bytes) whose construction info is a 0x14-byte
//! block. The vtable `010caaf4` is the one its RTTI names.
//!
//! **Threads.** Shapes are built, streamed and queried on the main thread and the Havok
//! threads: [`Threads::Both`] as the family. **Floats.** The Cinfo's floats are moved as words
//! through the x87 stack ([`x87_quiet_bits`]).

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine, Ret};

use super::FAMILY;

/// `operator new` (`00aa13e0`, cdecl, size), the pooled allocator at `011f6238` and its
/// allocate method `(size)` (`00aa3e40`), and the base constructor (`00c87c30`).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable::Kill` (`00c876a0`) and `bhkShape::LinkObject` (`00c84cc0`).
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
/// `NiStream::ResolveLinkID` (`00a64620`, `this` is the stream).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// The sized delete (`00aa1460`) and the destructor body (`00ccf4f0`).
const SIZED_DELETE: u32 = 0x00aa_1460;
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts (the sweep shape's own class has none).
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_CONVEX_SWEEP_SHAPE: u32 = 0x010c_aaf4;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
/// The floats copied into the construction info.
const FIRST_FLOAT: u32 = 0x010c_72bc;
const SECOND_FLOAT: u32 = 0x0101_7868;
const THIRD_FLOAT: u32 = 0x0101_712c;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;

/// Raises the per-thread allocation word to 0x10 and answers the old value.
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}

/// Puts the per-thread allocation word back.
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}

fn increment_count(e: &mut Engine, counter: u32) {
    let value = e.global::<u32>(counter);
    e.set_global(counter, value.wrapping_add(1));
}

// Typed from 00cc74d0
/// `QCinfoSize` of the sweep shape (the address is shared with other classes' identical code,
/// so the name is unconfirmed): takes no arguments and answers 0x14, the size of the
/// construction info this class builds.
pub fn fn_00cc74d0(_e: &mut Engine) -> u32 {
    0x14
}

// Typed from 00ccf4f0
/// `bhkConvexSweepShape` destructor body (the sized-delete wrapper at `00ccf5b0` calls it as
/// such): sets the class vtable, runs `bhkSerializable::Kill` and the `bhkConvexShape`
/// destructor body (`00c9fb00`).
pub fn bhk_convex_sweep_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CONVEX_SWEEP_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    typed_call!(
        FAMILY,
        0x00c9_fb00,
        super::convex_shape::bhk_convex_shape_destructor(e, this)
    );
}

/// `bhkConvexSweepShape::Init` body: a tail jump through the shape's virtual slot `0xBC` with `ECX`
/// still `this`, so the caller's stack words reach the virtual function unchanged and its
/// result is returned.
fn init_body(e: &mut Engine, this: Ptr, forwarded: &[u32]) -> Ret {
    e.vcall(this.addr(), 0xbc, forwarded)
}

// Typed from 00ccf560
/// `bhkConvexSweepShape::Init`: `this`, then the forwarded words, forwarded to the shape.
pub fn bhk_convex_sweep_shape_init_entry(e: &mut Engine, words: &[u32]) -> Ret {
    init_body(e, Ptr::new(words[0]), &words[1..])
}

// Typed from 00ccf570
/// `bhkConvexSweepShape::LoadBinary`: reads a link id from the stream
/// (`NiStream::ResolveLinkID`, `00a64620`), runs `bhkConvexShape::LoadBinary`, then calls the
/// stream's virtual slot `0x28` with the id.
pub fn bhk_convex_sweep_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let link_id = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    typed_call!(
        FAMILY,
        0x00c9_fbc0,
        super::convex_shape::bhk_convex_shape_load_binary(e, this, stream)
    );
    e.vcall(stream, 0x28, &args![link_id]);
}

// Typed from 00ccf5a0
/// `bhkConvexSweepShape::LinkObject`: a tail jump to `bhkShape::LinkObject` (`00c84cc0`) with
/// the same `(this, stream)`; its result is returned.
pub fn bhk_convex_sweep_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]).u32()
}

// Typed from 00ccf5d0
/// Allocates a 0x14-byte block (`operator new`) and constructs a `bhkConvexSweepShape` in it:
/// the base constructor (`00c87c30`), `+0xC` and `+0x10` cleared, then the vtable of each
/// class on the way down (`bhkShape`, `bhkSphereRepShape`, `bhkConvexShape`,
/// `bhkConvexSweepShape`) with the live-object count of the first three raised. Answers the
/// object, or 0 when the allocation fails.
pub fn fn_00ccf5d0(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, VTABLE_SHAPE);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(block, VTABLE_SPHERE_REP_SHAPE);
    increment_count(e, COUNT_SPHERE_REP_SHAPE);
    e.mem.set_u32(block, VTABLE_CONVEX_SHAPE);
    increment_count(e, COUNT_CONVEX_SHAPE);
    e.mem.set_u32(block, VTABLE_CONVEX_SWEEP_SHAPE);
    Ptr::new(block)
}

// Typed from 00ccf680
/// `bhkConvexSweepShape::CreateCinfo`, `(this, created)`: in the Havok allocation scope stores
/// into the byte at `created` whether the shape had no Cinfo (`+0xC` null); in that case
/// allocates a 0x14-byte block from the pool at `011f6238` (null stays null), fills it (`+0`
/// and `+8` zero, `+4`, `+0xC` and `+0x10` the floats at `010c72bc`, `01017868` and `0101712c`
/// through the x87 stack) and stores it at `+0xC`. Answers the Cinfo at `+0xC`.
pub fn bhk_convex_sweep_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let old = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let cinfo = e.call(POOL_ALLOCATE, &args![POOL, 0x14u32]).u32();
        if cinfo != 0 {
            e.mem.set_u32(cinfo, 0);
            let first = x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
            e.mem.set_u32(cinfo + 4, first);
            e.mem.set_u32(cinfo + 8, 0);
            let second = x87_quiet_bits(e.mem.u32(SECOND_FLOAT));
            e.mem.set_u32(cinfo + 0xc, second);
            let third = x87_quiet_bits(e.mem.u32(THIRD_FLOAT));
            e.mem.set_u32(cinfo + 0x10, third);
        }
        e.mem.set_u32(this.addr() + 0xc, cinfo);
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, old);
    cinfo
}

// Typed from 00ccf5b0
/// `bhkConvexSweepShape::_scalar_deleting_destructor_`: runs the destructor body at
/// `00ccf4f0`, then the sized delete (`00aa1460`, `(this, size)`) of 0x14 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn bhk_convex_sweep_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cc_f4f0,
        bhk_convex_sweep_shape_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00ccf550
/// `bhkConvexSweepShape::GetRTTI`: takes no arguments and returns the constant `012686b8`.
pub fn bhk_convex_sweep_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_86b8
}
