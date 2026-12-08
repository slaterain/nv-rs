//! The platform's Direct3D 9 buffers, shaders and vertex declarations (ADR-0007), made by the
//! device of `super::d3d9device`: `CreateVertexBuffer`, `CreateIndexBuffer`,
//! `CreateVertexShader`, `CreatePixelShader`, `CreateVertexDeclaration`, the objects they make,
//! and the device state that binds them (stream sources, indices, the vertex declaration and
//! FVF, the shaders and their constants), with the documented Direct3D 9 semantics, and the draws
//! (`DrawPrimitiveUP` as the retail runtime answered it, measured with `scripts/d3d9-capture
//! device`).
//!
//! Each object lives in engine memory with its vtable pointer at `+0`, each provided slot a
//! platform function at a code address of its kind (see the `*_CODE` constants); a slot not
//! provided stops the run as an open function. Dynamic buffers keep their contents in the
//! game's address space (what `Lock` hands out); static ones keep them outside it and hand out
//! a staging block while locked (`Kind::Buffer`'s `kept`); shaders and declarations keep the bytes the program
//! gave. Nothing is drawn yet.

use super::d3d9::{CODE_BASE, D3DERR_INVALIDCALL, D3D_OK, E_NOINTERFACE};
use super::d3d9device::{
    buffer_store, device_add_ref, device_release, forwarded, guid, iid_is, in_scene,
    wait_for_present, Store, IID_IUNKNOWN,
};
// What the `forwarded!` calls hand the real side, which only Windows has.
use super::d3d9device::Word;
use crate::{Engine, Ptr};
use engine_core::native_draw::NewBuffer;
use std::collections::HashMap;

/// Where each kind's slots sit.
pub const VERTEX_BUFFER_CODE: u32 = CODE_BASE + 0x0600;
pub const INDEX_BUFFER_CODE: u32 = CODE_BASE + 0x0680;
pub const VERTEX_SHADER_CODE: u32 = CODE_BASE + 0x0700;
pub const PIXEL_SHADER_CODE: u32 = CODE_BASE + 0x0740;
pub const DECLARATION_CODE: u32 = CODE_BASE + 0x0780;
/// The code of the table of the shaders, declarations (stage 4, PR 4.1, [`native_create_shader`])
/// and vertex and index buffers (PR 4.2, [`native_create_buffer`]) made natively: every slot traps
/// ([`trap`]), so code that still calls one through its Direct3D 9 interface is named: the run
/// stops with `NV_NATIVE_DRAW_CHECK` (and in this crate's tests); otherwise each caller is named
/// once and the call goes on as the old slot's. Its 14 slots are a buffer's (a shader's or a
/// declaration's five are the first five; past them it stops).
pub const NATIVE_CODE: u32 = CODE_BASE + 0x07c0;
/// Where that table is: a page of the layer's own outside the game's heap (`engine_core::mem`'s
/// `PLATFORM_AREA`, beside Bink's state page), mapped and filled with the first resource object, so
/// making it moves no heap block: a run lays the game's memory out as main does, with the native
/// resources on or off (one layout for a stepped compare of the two, and none shifted for players).
pub const NATIVE_TABLE: u32 = 0x7e15_0000;

/// `IDirect3DVertexBuffer9`'s and `IDirect3DIndexBuffer9`'s slots (d3d9.h order).
pub const BUFFER_SLOTS: [&str; 14] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "GetDevice",
    "SetPrivateData",
    "GetPrivateData",
    "FreePrivateData",
    "SetPriority",
    "GetPriority",
    "PreLoad",
    "GetType",
    "Lock",
    "Unlock",
    "GetDesc",
];
/// `IDirect3DVertexShader9`'s and `IDirect3DPixelShader9`'s slots; a declaration's fifth is
/// `GetDeclaration`.
pub const SHADER_SLOTS: [&str; 5] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "GetDevice",
    "GetFunction",
];

const IID_RESOURCE9: [u8; 16] = guid(
    0x05ee_c05d,
    0x8f7d,
    0x4362,
    [0xb9, 0x99, 0xd1, 0xba, 0xf3, 0x57, 0xc7, 0x04],
);
const IID_VERTEX_BUFFER9: [u8; 16] = guid(
    0xb64b_b1b5,
    0xfd70,
    0x4df6,
    [0xbf, 0x91, 0x19, 0xd0, 0xa1, 0x24, 0x55, 0xe3],
);
const IID_INDEX_BUFFER9: [u8; 16] = guid(
    0x7c9d_d65e,
    0xd3f7,
    0x4529,
    [0xac, 0xee, 0x78, 0x58, 0x30, 0xac, 0xde, 0x35],
);
const IID_VERTEX_SHADER9: [u8; 16] = guid(
    0xefc5_557e,
    0x6265,
    0x4613,
    [0x8a, 0x94, 0x43, 0x85, 0x78, 0x89, 0xeb, 0x36],
);
const IID_PIXEL_SHADER9: [u8; 16] = guid(
    0x6d3b_dbdc,
    0x5b02,
    0x4415,
    [0xb8, 0x52, 0xce, 0x5e, 0x8b, 0xcc, 0xb2, 0x89],
);
const IID_DECLARATION9: [u8; 16] = guid(
    0xdd13_c59c,
    0x36fa,
    0x4098,
    [0xa8, 0xfb, 0xc7, 0xed, 0x39, 0xdc, 0x85, 0x46],
);

/// `D3DFMT_VERTEXDATA`, `D3DFMT_INDEX16`, `D3DFMT_INDEX32`, `D3DRTYPE_VERTEXBUFFER`,
/// `D3DRTYPE_INDEXBUFFER`, `D3DPOOL_MANAGED`, `D3DUSAGE_DYNAMIC`.
const D3DFMT_VERTEXDATA: u32 = 100;
const D3DFMT_INDEX16: u32 = 101;
const D3DFMT_INDEX32: u32 = 102;
const D3DRTYPE_VERTEXBUFFER: u32 = 6;
const D3DRTYPE_INDEXBUFFER: u32 = 7;
const D3DPOOL_MANAGED: u32 = 1;
const D3DUSAGE_DYNAMIC: u32 = 0x200;
/// The token that ends a shader's function (`D3DPS_END`/`D3DVS_END`) and the stream number of
/// `D3DDECL_END`.
const SHADER_END: u32 = 0x0000_ffff;
const DECL_END_STREAM: u16 = 0xff;
/// The stream count the device takes (`MaxStreams` is at most 16) and the constant register
/// counts kept: float registers (vertex 256, pixel 224 in shader model 3), integer and boolean
/// registers (16 each).
const STREAMS: u32 = 16;
const VERTEX_FLOAT_REGISTERS: u32 = 256;
const PIXEL_FLOAT_REGISTERS: u32 = 224;
const INT_REGISTERS: u32 = 16;
const BOOL_REGISTERS: u32 = 16;
/// Register slots kept per constant kind (the most any kind has).
pub(super) const CONSTANT_SLOTS: usize = 256;

/// What an object of this module is.
#[derive(Debug, Clone)]
enum Kind {
    /// A vertex or index buffer: its description words (vertex: Format, Type, Usage, Pool,
    /// Size, FVF; index: the first five), its memory in the game's address space (0 when its
    /// bytes are `kept` outside it) and the open locks.
    Buffer {
        desc: Vec<u32>,
        bits: u32,
        locks: u32,
        /// A static buffer's bytes kept outside the game's address space, in host memory
        /// (empty while every byte is 0); none for a buffer in the game's memory (`bits`).
        ///
        /// Static buffers (no `D3DUSAGE_DYNAMIC`) are in the game's address space only while
        /// the game has them locked (ADR-0015, as texture levels): the first open `Lock` copies
        /// the bytes into a block of the game's memory the buffer's size (the staging block)
        /// and answers the address of the lock's offset in it; nested locks answer into the same
        /// block; each `Unlock` sends its range to the real buffer as before, and the last copies
        /// the block back here. The block is freed at the next `Present`
        /// (`super::d3d9device::wait_for_present`), so code that still reads through the lock's
        /// address just after the unlock reads the buffer's bytes. What the game sees through
        /// its locks is the same as with the bytes in its memory: the bytes (zero until written,
        /// also after `D3DLOCK_DISCARD`), the offset, nested locks, every byte written kept (a
        /// read-only lock's too); only the block's address changes from one first lock to the
        /// next, as Direct3D leaves it to the runtime. The real buffer is never read back: the
        /// game's buffers are write-only (`D3DUSAGE_WRITEONLY`), whose reads Direct3D leaves
        /// undefined. Dynamic buffers, locked many times a frame, keep their bytes in the game's
        /// memory.
        /// `NV_D3D9_BUFFERS=check` compares each buffer with its block at its last unlock and
        /// again when the block is freed (`super::d3d9device::Store`).
        kept: Option<Vec<u8>>,
        /// While such a buffer is locked: the staging block its first open lock handed out
        /// (nested locks share it).
        staging: u32,
    },
    /// A shader's tokens (vertex or pixel by its code base).
    Shader { tokens: Vec<u8> },
    /// A vertex declaration's elements, `D3DDECL_END` included.
    Declaration { elements: Vec<u8> },
}

#[derive(Debug, Clone)]
pub(super) struct Object {
    /// The program's references (what `AddRef` and `Release` answer).
    pub(super) references: u32,
    /// The device's bindings of it (stream sources, indices, declaration, shaders): kept apart
    /// from the program's count, as the retail runtime keeps them (`d3d9-capture device refs`,
    /// 2026-10-27: binding leaves `AddRef`/`Release` unchanged, a `Release` to 0 while bound
    /// answers 0 and the object lives on until unbound).
    pub(super) bound: u32,
    device: u32,
    pub(super) code: u32,
    kind: Kind,
    /// Made natively (stage 4, PRs 4.1 and 4.2): its table is the trapping one ([`NATIVE_TABLE`]),
    /// the game counts it through the layer ([`native_add_ref`], [`native_release`]) and locks a
    /// buffer through it ([`native_lock`], [`native_unlock`], [`native_buffer_desc`]).
    pub(super) native: bool,
}

/// The state a device binds (per device).
#[derive(Debug, Clone, Default)]
pub(super) struct Bindings {
    /// Stream sources: (buffer, offset, stride), held.
    pub(super) streams: engine_core::AddrMap<u32, (u32, u32, u32)>,
    pub(super) indices: u32,
    pub(super) declaration: u32,
    pub(super) fvf: u32,
    /// Whether `SetFVF` came after `SetVertexDeclaration` (the layout the backend draws with is the
    /// last set): what a native section (`super::d3d9device`'s `native`) loads.
    pub(super) fvf_last: bool,
    pub(super) vertex_shader: u32,
    pub(super) pixel_shader: u32,
    /// Constant registers as their 4 words each at `kind * CONSTANT_SLOTS + register`: kinds
    /// 0..2 vertex float, int, bool; 3..5 pixel float, int, bool (a bool register keeps one
    /// word); `constants_set` has a bit for each register set. Both empty until the first set.
    pub(super) constants: Vec<[u32; 4]>,
    pub(super) constants_set: Vec<u64>,
    /// The stride `GetStreamSource` reports for a stream that holds no buffer (0 unless a
    /// failed `DrawPrimitiveUP` left one, measured).
    pub(super) empty_strides: engine_core::AddrMap<u32, u32>,
    /// Whether a `DrawPrimitiveUP` has succeeded in a scene on this device (from then on the
    /// runtime takes them outside a scene too, measured).
    pub(super) drawn_from_memory: bool,
}

/// The buffers, shaders and declarations (`d3d9::DeviceState`).
#[derive(Debug, Default)]
pub struct Resources {
    vtables: HashMap<u32, u32>,
    /// The slots were registered with real threads on ([`register_code`]).
    slots_threaded: bool,
    pub(super) objects: engine_core::AddrMap<u32, Object>,
    /// Each device's bindings, made at its first use: a short list (one entry a device, the
    /// game makes one), found by comparing the device, where a hash map's probe of its large
    /// entries cost more on each of the thousands of calls a frame.
    pub(super) bindings: Vec<(u32, Bindings)>,
    /// The drawing side's copies of the bindings while a cut is open (`super::d3d9draw`).
    draw_bindings: Vec<(u32, Bindings)>,
    /// `NV_D3D9_BUFFERS=check`: the last unlocks whose buffer read back the same as its staging
    /// block, and those that did not; the bytes compared.
    round_trips: [u64; 2],
    round_trip_bytes: u64,
    /// The last `Set*ShaderConstant*` the model took set every register to the words it already
    /// held (each set before): its forwarding may leave it out (`super::d3d9device::skip_repeats`).
    constants_repeat: bool,
    /// Whether constant sets ([`set_constants_one_pass`]), stream sources and draws
    /// ([`stream_source_one_pass`], [`draw_one_pass`]), and render, texture stage and sampler
    /// states and textures (`super::d3d9device`) take the model and the forwarding in one pass
    /// ([`one_pass_in`]): on unless `NV_D3D9_ONE_PASS=0`, read at the first set; tests set it
    /// ([`one_pass_for_tests`]).
    one_pass: Option<bool>,
    /// The shaders, declarations, buffers and textures made natively, for the log
    /// ([`native_report`]).
    pub(super) native: NativeCounts,
}

/// The kinds of objects made natively, as [`NativeCounts`] counts them: vertex shaders, pixel shaders,
/// declarations (PR 4.1), vertex buffers, index buffers (PR 4.2), textures, cube textures (PR 4.3).
pub(super) const NATIVE_KINDS: usize = 7;
/// Their names, for the log.
const NATIVE_KIND_NAMES: [&str; NATIVE_KINDS] = [
    "vertex shader",
    "pixel shader",
    "vertex declaration",
    "vertex buffer",
    "index buffer",
    "texture",
    "cube texture",
];

/// What the native resources did since the run began (stage 4, PRs 4.1 to 4.3), for the log.
#[derive(Debug, Default)]
pub(super) struct NativeCounts {
    /// Made natively, by kind ([`NATIVE_KINDS`]).
    pub(super) made: [u64; NATIVE_KINDS],
    /// Counts raised and given back through the layer, and the native objects gone.
    pub(super) add_refs: u64,
    pub(super) releases: u64,
    gone: u64,
    /// Made the old way (through the device's slot) while the run makes them natively, by kind; and
    /// the callers named ([`old_way`]).
    old_way: [u64; NATIVE_KINDS],
    named: Vec<[u32; OLD_WAY_FRAMES]>,
    /// Native buffers' locks, unlocks and descriptions through the layer (PR 4.2).
    locks: u64,
    unlocks: u64,
    descs: u64,
    /// Calls of native textures' and their levels' interfaces through the layer (PR 4.3): level
    /// locks (a texture's or a level's) and every other call.
    pub(super) texture_locks: u64,
    pub(super) texture_calls: u64,
}

/// The guest frames that tell two callers of a creation the old way apart ([`old_way`]).
const OLD_WAY_FRAMES: usize = 6;
/// Distinct callers of creations the old way the log names for the run.
const OLD_WAY_NAMED: usize = 32;
/// Distinct callers of a native object's old interface the log names for the run ([`trap`]): PR 4.3 adds
/// three trapping tables (a texture's 22 slots, a cube texture's 22, a level's 17) to the buffers' 14, so
/// twice the creations' cap (the two tests that let traps go on name 40 between them in one process).
const TRAPS_NAMED_MAX: usize = 64;

/// `NV_D3D9_ONE_PASS`: on unless `0`.
fn one_pass_wanted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NV_D3D9_ONE_PASS").map_or(true, |v| v != "0"))
}

/// Whether the sets that take one pass (constants here, states in `super::d3d9device`) do in this
/// run: `NV_D3D9_ONE_PASS`, read at the first such set, or what a test set.
#[inline]
pub(super) fn one_pass_in(r: &mut Resources) -> bool {
    *r.one_pass.get_or_insert_with(one_pass_wanted)
}

/// Tests: whether `e`'s constant and state sets take one pass ([`one_pass_in`]), in place of
/// `NV_D3D9_ONE_PASS`.
#[cfg(test)]
pub(crate) fn one_pass_for_tests(e: &mut Engine, on: bool) {
    resources(e).one_pass = Some(on);
}

fn resources(e: &mut Engine) -> &mut Resources {
    &mut device!(e).device_objects.resources
}

fn object(e: &mut Engine, this: Ptr) -> &mut Object {
    resources(e)
        .objects
        .get_mut(&this.addr())
        .expect("a Direct3D 9 buffer, shader or declaration of this layer")
}

/// The bindings of `device` as this call sees them: the drawing side's copy for a call from the
/// drawing side of an open cut, main's otherwise.
fn bindings(e: &mut Engine, device: Ptr) -> &mut Bindings {
    let objects = &mut device!(e).device_objects;
    let list = side_list(&objects.draw, &mut objects.resources);
    bindings_in(list, device.addr())
}

/// Tests: a binding of `device` as this call sees it, by name: `declaration`, `vertex shader`,
/// `pixel shader`, `fvf`, `indices`, `drawn from memory`, `stream N` (buffer, offset, stride,
/// empty stride) or `constant K R` (kind `K`'s register `R`: its words and whether it is set).
#[cfg(test)]
pub(super) fn binding(e: &mut Engine, device: u32, what: &str) -> Vec<u32> {
    let b = bindings(e, Ptr::new(device));
    let words: Vec<&str> = what.split(' ').collect();
    match words.as_slice() {
        ["declaration"] => vec![b.declaration],
        ["vertex", "shader"] => vec![b.vertex_shader],
        ["pixel", "shader"] => vec![b.pixel_shader],
        ["fvf"] => vec![b.fvf],
        ["indices"] => vec![b.indices],
        ["drawn", "from", "memory"] => vec![u32::from(b.drawn_from_memory)],
        ["stream", n] => {
            let n: u32 = n.parse().unwrap();
            let (buffer, offset, stride) = b.streams.get(&n).copied().unwrap_or_default();
            let empty = b.empty_strides.get(&n).copied().unwrap_or(u32::MAX);
            vec![buffer, offset, stride, empty]
        }
        ["constant", k, r] => {
            let slot = k.parse::<usize>().unwrap() * CONSTANT_SLOTS + r.parse::<usize>().unwrap();
            let set = b
                .constants_set
                .get(slot / 64)
                .is_some_and(|w| w & (1 << (slot % 64)) != 0);
            let words = b.constants.get(slot).copied().unwrap_or_default();
            words.into_iter().chain([u32::from(set)]).collect()
        }
        _ => panic!("no binding {what}"),
    }
}

/// Tests: what the module holds, in a fixed order: each object's address, references and
/// bindings (address order), then each device's streams and empty strides, main's then the
/// drawing side's copies.
#[cfg(test)]
pub(super) fn held_for_tests(e: &mut Engine) -> Vec<u32> {
    let r = resources(e);
    let mut objects: Vec<_> = r
        .objects
        .iter()
        .map(|(a, o)| [*a, o.references, o.bound])
        .collect();
    objects.sort_unstable();
    let mut out: Vec<u32> = objects.into_iter().flatten().collect();
    for list in [&r.bindings, &r.draw_bindings] {
        out.push(u32::MAX);
        for (device, b) in list {
            out.push(*device);
            let mut streams: Vec<_> = b.streams.iter().map(|(s, v)| [*s, v.0, v.1, v.2]).collect();
            streams.sort_unstable();
            out.extend(streams.into_iter().flatten());
            out.push(u32::MAX - 1);
            let mut empty: Vec<_> = b.empty_strides.iter().map(|(s, v)| [*s, *v]).collect();
            empty.sort_unstable();
            out.extend(empty.into_iter().flatten());
        }
    }
    out
}

/// The bindings list a call sees ([`bindings`]).
#[inline]
fn side_list<'a>(
    draw: &super::d3d9draw::DrawSide,
    r: &'a mut Resources,
) -> &'a mut Vec<(u32, Bindings)> {
    if super::d3d9draw::drawing_side(draw) {
        &mut r.draw_bindings
    } else {
        &mut r.bindings
    }
}

/// Notes that main set `key` while a cut is open.
fn mark(e: &mut Engine, key: super::d3d9draw::Key) {
    if super::d3d9draw::any_cut() {
        super::d3d9draw::main_set(&mut device!(e).device_objects.draw, key);
    }
}

/// The bindings of `device` in `list`, made empty at its first use.
#[inline]
pub(super) fn bindings_in(list: &mut Vec<(u32, Bindings)>, device: u32) -> &mut Bindings {
    let at = match list.iter().position(|(d, _)| *d == device) {
        Some(at) => at,
        None => {
            list.push((device, Bindings::default()));
            list.len() - 1
        }
    };
    &mut list[at].1
}

/// Registers this module's slots and makes its vtables (once).
pub(super) fn register_code(e: &mut Engine) {
    // When this engine lacks them, and once after real threads start if they were registered before it (the start
    // puts those behind the kernel lock alone; a registration after it, behind the device lock). With real threads
    // each registration is a late one every thread takes in, so one at each creation would grow that list without end.
    let threaded = e.real.is_some();
    if !e.is_registered(VERTEX_BUFFER_CODE) || (threaded && !resources(e).slots_threaded) {
        resources(e).slots_threaded = threaded;
        let buffer: [(u32, crate::AbiFn); 9] = [
            (0, crate::entry!(0, query_interface(Ptr, Ptr, Ptr) -> u32).1),
            (1, crate::entry!(0, add_ref(Ptr) -> u32).1),
            (2, crate::entry!(0, release(Ptr) -> u32).1),
            (3, crate::entry!(0, get_device(Ptr, Ptr) -> u32).1),
            (9, crate::entry!(0, pre_load(Ptr)).1),
            (10, crate::entry!(0, get_type(Ptr) -> u32).1),
            (11, crate::entry!(0, lock(Ptr, u32, u32, Ptr, u32) -> u32).1),
            (12, crate::entry!(0, unlock(Ptr) -> u32).1),
            (13, crate::entry!(0, buffer_get_desc(Ptr, Ptr) -> u32).1),
        ];
        for base in [VERTEX_BUFFER_CODE, INDEX_BUFFER_CODE] {
            for (slot, f) in buffer {
                e.register(base + 4 * slot, f);
            }
        }
        let shader: [(u32, crate::AbiFn); 5] = [
            (0, crate::entry!(0, query_interface(Ptr, Ptr, Ptr) -> u32).1),
            (1, crate::entry!(0, add_ref(Ptr) -> u32).1),
            (2, crate::entry!(0, release(Ptr) -> u32).1),
            (3, crate::entry!(0, get_device(Ptr, Ptr) -> u32).1),
            (4, crate::entry!(0, get_bytes(Ptr, Ptr, Ptr) -> u32).1),
        ];
        for base in [VERTEX_SHADER_CODE, PIXEL_SHADER_CODE, DECLARATION_CODE] {
            for (slot, f) in shader {
                e.register(base + 4 * slot, f);
            }
        }
    }
    if resources(e).vtables.is_empty() {
        // The trapping table's slots, registered once (with real threads a registration after the
        // start is a late one every thread takes in), and its page.
        let traps: [crate::AbiFn; 14] = [
            crate::entry!(0, trap_query_interface(Ptr, u32, u32) -> u32).1,
            crate::entry!(0, trap_add_ref(Ptr) -> u32).1,
            crate::entry!(0, trap_release(Ptr) -> u32).1,
            crate::entry!(0, trap_get_device(Ptr, u32) -> u32).1,
            crate::entry!(0, trap_get_bytes(Ptr, u32, u32) -> u32).1,
            crate::entry!(0, trap_5(Ptr) -> u32).1,
            crate::entry!(0, trap_6(Ptr) -> u32).1,
            crate::entry!(0, trap_7(Ptr) -> u32).1,
            crate::entry!(0, trap_8(Ptr) -> u32).1,
            crate::entry!(0, trap_9(Ptr) -> u32).1,
            crate::entry!(0, trap_10(Ptr) -> u32).1,
            crate::entry!(0, trap_lock(Ptr, u32, u32, u32, u32) -> u32).1,
            crate::entry!(0, trap_unlock(Ptr) -> u32).1,
            crate::entry!(0, trap_get_desc(Ptr, u32) -> u32).1,
        ];
        for (slot, f) in traps.into_iter().enumerate() {
            e.register(NATIVE_CODE + 4 * slot as u32, f);
        }
        if !e.mem.is_mapped(NATIVE_TABLE) {
            e.mem.map(NATIVE_TABLE, 0x1000);
        }
        for slot in 0..BUFFER_SLOTS.len() as u32 {
            e.mem
                .set_u32(NATIVE_TABLE + 4 * slot, NATIVE_CODE + 4 * slot);
        }
        // The native textures', cube textures' and levels' tables on the same page (PR 4.3).
        super::d3d9device::native_texture::register_traps(e);
        for (base, slots) in [
            (VERTEX_BUFFER_CODE, BUFFER_SLOTS.len()),
            (INDEX_BUFFER_CODE, BUFFER_SLOTS.len()),
            (VERTEX_SHADER_CODE, SHADER_SLOTS.len()),
            (PIXEL_SHADER_CODE, SHADER_SLOTS.len()),
            (DECLARATION_CODE, SHADER_SLOTS.len()),
        ] {
            let table = e.mem.alloc(4 * slots as u32);
            for i in 0..slots as u32 {
                e.mem.set_u32(table + 4 * i, base + 4 * i);
            }
            resources(e).vtables.insert(base, table);
        }
    }
}

/// Makes an object of `code`'s kind for `device` (counted once; the device counted too).
fn make(e: &mut Engine, device: Ptr, code: u32, kind: Kind) -> u32 {
    make_as(e, device, code, kind, false)
}

/// [`make`]; `native`: a shader, declaration or buffer made natively, whose table is the trapping
/// one ([`NATIVE_TABLE`]).
fn make_as(e: &mut Engine, device: Ptr, code: u32, kind: Kind, native: bool) -> u32 {
    register_code(e);
    if super::d3d9draw::drawing_side(&device!(e).device_objects.draw) {
        let what = match code {
            VERTEX_BUFFER_CODE => "vertex buffer",
            INDEX_BUFFER_CODE => "index buffer",
            DECLARATION_CODE => "vertex declaration",
            _ => "shader",
        };
        super::d3d9draw::created_on_drawing_side(e, what);
    }
    let object = e.mem.alloc(8);
    let table = if native {
        NATIVE_TABLE
    } else {
        resources(e).vtables[&code]
    };
    e.mem.set_u32(object, table);
    resources(e).objects.insert(
        object,
        Object {
            references: 1,
            bound: 0,
            device: device.addr(),
            code,
            kind,
            native,
        },
    );
    device_add_ref(e, device);
    object
}

/// Whether `pool` is a `D3DPOOL` value (default, managed, system memory, scratch).
fn is_pool(pool: u32) -> bool {
    pool <= 3
}

/// A new buffer's bytes (`length`, zero): a block of the game's memory for a dynamic buffer, else kept outside it in host memory
/// (`Kind::Buffer`'s `kept`).
fn buffer_memory(e: &mut Engine, length: u32, usage: u32) -> (u32, Option<Vec<u8>>) {
    if usage & D3DUSAGE_DYNAMIC != 0 {
        (e.mem.alloc(length), None)
    } else {
        (0, Some(Vec::new()))
    }
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateVertexBuffer (vtable +0x68)
/// `CreateVertexBuffer(length, usage, FVF, pool, out, shared handle)`: a buffer of `length`
/// bytes (zero-filled), kept as [`buffer_memory`] says. A zero length, a null out, a shared handle
/// (Direct3D 9Ex only), a pool that is no `D3DPOOL` or `D3DUSAGE_DYNAMIC` in `D3DPOOL_MANAGED`
/// answer `D3DERR_INVALIDCALL`.
pub(super) fn create_vertex_buffer(
    e: &mut Engine,
    this: Ptr,
    length: u32,
    usage: u32,
    fvf: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    old_way(e, 3);
    let buffer = NewBuffer {
        index: false,
        length,
        usage,
        format: fvf,
        pool,
        shared,
    };
    make_buffer(e, this, buffer, out, false)
}

/// [`create_vertex_buffer`] and [`create_index_buffer`]: the checks, then the buffer's memory, the
/// object (`native`: made natively, its table the trapping one, stage 4, PR 4.2) and its command.
fn make_buffer(e: &mut Engine, this: Ptr, b: NewBuffer, out: Ptr, native: bool) -> u32 {
    if b.length == 0 || out.is_null() || b.shared != 0 || !is_pool(b.pool) {
        return D3DERR_INVALIDCALL;
    }
    if b.index && b.format != D3DFMT_INDEX16 && b.format != D3DFMT_INDEX32 {
        return D3DERR_INVALIDCALL;
    }
    if b.usage & D3DUSAGE_DYNAMIC != 0 && b.pool == D3DPOOL_MANAGED {
        return D3DERR_INVALIDCALL;
    }
    let (bits, kept) = buffer_memory(e, b.length, b.usage);
    let (code, desc) = if b.index {
        let desc = vec![b.format, D3DRTYPE_INDEXBUFFER, b.usage, b.pool, b.length];
        (INDEX_BUFFER_CODE, desc)
    } else {
        let desc = vec![
            D3DFMT_VERTEXDATA,
            D3DRTYPE_VERTEXBUFFER,
            b.usage,
            b.pool,
            b.length,
            b.format,
        ];
        (VERTEX_BUFFER_CODE, desc)
    };
    let buffer = make_as(
        e,
        this,
        code,
        Kind::Buffer {
            desc,
            bits,
            locks: 0,
            kept,
            staging: 0,
        },
        native,
    );
    e.mem.set_u32(out.addr(), buffer);
    super::d3d9real::buffer_created(
        e,
        this.addr(),
        buffer,
        b.index,
        b.length,
        b.usage,
        b.format,
        b.pool,
    );
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateIndexBuffer (vtable +0x6C)
/// `CreateIndexBuffer(length, usage, format, pool, out, shared handle)`: as
/// [`create_vertex_buffer`]; the format must be `D3DFMT_INDEX16` or `D3DFMT_INDEX32`.
pub(super) fn create_index_buffer(
    e: &mut Engine,
    this: Ptr,
    length: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    old_way(e, 4);
    let buffer = NewBuffer {
        index: true,
        length,
        usage,
        format,
        pool,
        shared,
    };
    make_buffer(e, this, buffer, out, false)
}

/// A shader function's bytes: its tokens up to and including the end token.
fn shader_tokens(e: &Engine, function: u32) -> Vec<u8> {
    let mut at = function;
    loop {
        let token = e.mem.u32(at);
        at += 4;
        if token == SHADER_END {
            break;
        }
    }
    e.mem.bytes(function, at - function)
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateVertexShader (vtable +0x16C)
/// `CreateVertexShader(function, out)`: a shader holding the function's tokens (up to the end
/// token). A null function or out answers `D3DERR_INVALIDCALL`. The runtime's validation of
/// the tokens is not reproduced: the game's shaders are the ones its own packages hold.
pub(super) fn create_vertex_shader(e: &mut Engine, this: Ptr, function: Ptr, out: Ptr) -> u32 {
    old_way(e, 0);
    if function.is_null() || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let tokens = shader_tokens(e, function.addr());
    let shader = make(e, this, VERTEX_SHADER_CODE, Kind::Shader { tokens });
    e.mem.set_u32(out.addr(), shader);
    if let Kind::Shader { tokens } = &object(e, Ptr::new(shader)).kind.clone() {
        super::d3d9real::shader_created(e, this.addr(), shader, false, tokens);
    }
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreatePixelShader (vtable +0x1A8)
/// `CreatePixelShader(function, out)`: as [`create_vertex_shader`].
pub(super) fn create_pixel_shader(e: &mut Engine, this: Ptr, function: Ptr, out: Ptr) -> u32 {
    old_way(e, 1);
    if function.is_null() || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let tokens = shader_tokens(e, function.addr());
    let shader = make(e, this, PIXEL_SHADER_CODE, Kind::Shader { tokens });
    e.mem.set_u32(out.addr(), shader);
    if let Kind::Shader { tokens } = &object(e, Ptr::new(shader)).kind.clone() {
        super::d3d9real::shader_created(e, this.addr(), shader, true, tokens);
    }
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateVertexDeclaration (vtable +0x158)
/// `CreateVertexDeclaration(elements, out)`: a declaration holding the 8-byte
/// `D3DVERTEXELEMENT9`s up to and including `D3DDECL_END` (stream 0xFF). A null pointer
/// answers `D3DERR_INVALIDCALL`.
pub(super) fn create_vertex_declaration(e: &mut Engine, this: Ptr, elements: Ptr, out: Ptr) -> u32 {
    old_way(e, 2);
    if elements.is_null() || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let bytes = declaration_elements(e, elements.addr());
    let declaration = make(
        e,
        this,
        DECLARATION_CODE,
        Kind::Declaration { elements: bytes },
    );
    e.mem.set_u32(out.addr(), declaration);
    if let Kind::Declaration { elements } = &object(e, Ptr::new(declaration)).kind.clone() {
        super::d3d9real::declaration_created(e, this.addr(), declaration, elements);
    }
    D3D_OK
}

/// A declaration's 8-byte `D3DVERTEXELEMENT9`s at `elements` up to and including `D3DDECL_END`
/// (stream 0xFF).
fn declaration_elements(e: &Engine, elements: u32) -> Vec<u8> {
    let mut at = elements;
    loop {
        let stream = e.mem.u16(at);
        at += 8;
        if stream == DECL_END_STREAM {
            break;
        }
    }
    e.mem.bytes(elements, at - elements)
}

// ---- Stage 4, PR 4.1 (`measure\dx9-removal` DESIGN.md B.2, B.7): shaders and declarations made
// natively (`engine_core::native_draw::Resources`). The game's code that made them through the
// device's slots and counted them through their own interface calls these (no device vtable, no
// device entry); the object stays the model's (its address is the handle the game keeps, the
// bindings and the sections take it as before), its table traps, and its creation reaches the
// renderer's converter in the stream's order (the same command the device's slot sends).
//
// PR 4.2 (DESIGN F stage 4, B.2): the vertex and index buffers the same way. The geometry manager
// makes them through the layer (`native_create_buffer`: the same memory, object and `CreateBuffer`
// command as the device's slot), and the game's code locks, unlocks and describes a native one
// through the layer (`native_lock`, `native_unlock`, `native_buffer_desc`: the model's own lock
// and unlock, so the same `UploadBuffer` in the stream's order; inside a section a lock is still a
// boundary, B.10's flush before the upload), not through its Direct3D 9 interface, which traps.

/// The layer's side of `engine_core::native_draw::Resources` (`super::d3d9device`'s hooks).
pub(super) const NATIVE_RESOURCES: engine_core::native_draw::Resources =
    engine_core::native_draw::Resources {
        on: native_on,
        create_shader: native_create_shader,
        create_declaration: native_create_declaration,
        add_ref: native_add_ref,
        release: native_release,
        create_buffer: native_create_buffer,
        lock: native_lock,
        unlock: native_unlock,
        buffer_desc: native_buffer_desc,
        slot_own: native_slot_own,
        create_texture: super::d3d9device::native_texture::create,
        texture: super::d3d9device::native_texture::call,
        trap_code: NATIVE_CODE,
    };

/// Whether the run's shaders, declarations and vertex and index buffers are made natively: as a
/// section opens, only when wgpu alone draws (the real Direct3D 9 backend and the tee make their own
/// from the commands, which stay the same, but a fallback keeps every path as it was) and the
/// stream is not recorded.
fn native_on(_e: &Engine) -> bool {
    super::d3d9device::native::resources_allowed()
}

/// The device's `CreateVertexShader` (`pixel` false) or `CreatePixelShader`, made natively: as
/// [`create_vertex_shader`] (a null function or out answers `D3DERR_INVALIDCALL`), the object's
/// table the trapping one. The device lock is taken here (no device entry takes it), as the device
/// entry takes it for the slot this stands in for (`device_call_guard`, REVIEW-1319 low 3).
fn native_create_shader(e: &mut Engine, device: u32, pixel: bool, function: u32, out: u32) -> u32 {
    old_call_step(e, device, if pixel { 4 * 106 } else { 4 * 91 });
    let _device = engine_core::real_threads::device_call_guard(e);
    if function == 0 || out == 0 {
        return D3DERR_INVALIDCALL;
    }
    let tokens = shader_tokens(e, function);
    let code = if pixel {
        PIXEL_SHADER_CODE
    } else {
        VERTEX_SHADER_CODE
    };
    let shader = make_as(
        e,
        Ptr::new(device),
        code,
        Kind::Shader { tokens: Vec::new() },
        true,
    );
    e.mem.set_u32(out, shader);
    super::d3d9real::shader_created(e, device, shader, pixel, &tokens);
    let r = resources(e);
    if let Some(o) = r.objects.get_mut(&shader) {
        o.kind = Kind::Shader { tokens };
    }
    first_native(r);
    r.native.made[usize::from(pixel)] += 1;
    D3D_OK
}

/// The device's `CreateVertexDeclaration`, made natively: as [`create_vertex_declaration`].
fn native_create_declaration(e: &mut Engine, device: u32, elements: u32, out: u32) -> u32 {
    old_call_step(e, device, 4 * 86);
    let _device = engine_core::real_threads::device_call_guard(e);
    if elements == 0 || out == 0 {
        return D3DERR_INVALIDCALL;
    }
    let bytes = declaration_elements(e, elements);
    let declaration = make_as(
        e,
        Ptr::new(device),
        DECLARATION_CODE,
        Kind::Declaration {
            elements: Vec::new(),
        },
        true,
    );
    e.mem.set_u32(out, declaration);
    super::d3d9real::declaration_created(e, device, declaration, &bytes);
    let r = resources(e);
    if let Some(o) = r.objects.get_mut(&declaration) {
        o.kind = Kind::Declaration { elements: bytes };
    }
    first_native(r);
    r.native.made[2] += 1;
    D3D_OK
}

/// Whether `device`'s create slot at byte offset `slot` still reaches the layer's own function
/// (REVIEW-1303 low 3): the slot's vtable word the layer's address for it, and the function registered
/// there the layer's (`super::d3d9device::CREATE`). A mod that replaced the word or registered over the
/// address makes its own objects: the creation then goes through the slot. Asked at each creation.
fn native_slot_own(e: &Engine, device: u32, slot: u32) -> bool {
    let addr = super::d3d9device::DEVICE_CODE.wrapping_add(slot);
    let Some(own) = super::d3d9device::CREATE
        .iter()
        .find(|(s, _)| 4 * s == slot)
        .map(|c| c.1)
    else {
        return false;
    };
    e.mem.u32(e.mem.u32(device).wrapping_add(slot)) == addr
        && engine_core::real_threads::registered_behind_lock(e, addr)
            .is_some_and(|f| engine_core::abi::same_fn(f, own))
}

/// The device's `CreateVertexBuffer` or `CreateIndexBuffer` (stage 4, PR 4.2), made natively: as
/// [`create_vertex_buffer`] and [`create_index_buffer`] ([`make_buffer`]: the same checks and
/// answers, the same memory and command), the object's table the trapping one. The device lock is
/// taken here, as the device entry takes it (REVIEW-1319 low 3).
fn native_create_buffer(e: &mut Engine, device: u32, b: NewBuffer, out: u32) -> u32 {
    old_call_step(e, device, if b.index { 4 * 27 } else { 4 * 26 });
    let _device = engine_core::real_threads::device_call_guard(e);
    let hr = make_buffer(e, Ptr::new(device), b, Ptr::new(out), true);
    if hr == D3D_OK {
        let r = resources(e);
        first_native(r);
        r.native.made[3 + usize::from(b.index)] += 1;
    }
    hr
}

/// A native buffer's `Lock` (stage 4, PR 4.2): the layer's lock of the buffer ([`lock`]: the same
/// model, the same range kept for the unlock's upload) with no vtable read and no call by address,
/// the device lock taken here as the device entry takes it for the old slot (`device_call_guard`:
/// a world-draw half's hold given up to a waiting thread, REVIEW-1319 low 3). Dynamic geometry locks
/// many times a frame: this adds nothing to the old call but the layer's count.
fn native_lock(e: &mut Engine, buffer: u32, offset: u32, size: u32, out: u32, flags: u32) -> u32 {
    let _device = engine_core::real_threads::device_call_guard(e);
    own_slot_step(e, buffer, 11);
    lock_counted(e, buffer, offset, size, out, flags)
}

/// [`native_lock`]'s work under the device lock, the time slice counted by the caller (a trap's
/// forward: its vtable call counted it, REVIEW-1319 low 2).
fn lock_counted(e: &mut Engine, buffer: u32, offset: u32, size: u32, out: u32, flags: u32) -> u32 {
    let hr = lock(e, Ptr::new(buffer), offset, size, Ptr::new(out), flags);
    native_counts(e).locks += 1;
    hr
}

/// A native buffer's `Unlock`, as [`native_lock`] ([`unlock`]: the locked range goes to the renderer).
fn native_unlock(e: &mut Engine, buffer: u32) -> u32 {
    let _device = engine_core::real_threads::device_call_guard(e);
    own_slot_step(e, buffer, 12);
    unlock_counted(e, buffer)
}

/// [`native_unlock`]'s work, as [`lock_counted`].
fn unlock_counted(e: &mut Engine, buffer: u32) -> u32 {
    let hr = unlock(e, Ptr::new(buffer));
    native_counts(e).unlocks += 1;
    hr
}

/// A native buffer's `GetDesc`, as [`native_lock`] ([`buffer_get_desc`]).
fn native_buffer_desc(e: &mut Engine, buffer: u32, out: u32) -> u32 {
    let _device = engine_core::real_threads::device_call_guard(e);
    own_slot_step(e, buffer, 13);
    desc_counted(e, buffer, out)
}

/// [`native_buffer_desc`]'s work, as [`lock_counted`].
fn desc_counted(e: &mut Engine, buffer: u32, out: u32) -> u32 {
    let hr = buffer_get_desc(e, Ptr::new(buffer), Ptr::new(out));
    native_counts(e).descs += 1;
    hr
}

/// The native resources' counts for the log, reached without a native section's boundary (a count
/// is no reach of the device state a section keeps: the call before it made any boundary it needs).
pub(super) fn native_counts(e: &mut Engine) -> &mut NativeCounts {
    let held = crate::device_held(e);
    &mut crate::device_raw(&mut e.device, held)
        .device_objects
        .resources
        .native
}

/// The log's line at the run's first native resource.
pub(super) fn first_native(r: &Resources) {
    if r.native.made == [0; NATIVE_KINDS] {
        eprintln!(
            "NV_NATIVE_DRAW (on): the game's shaders, vertex declarations, vertex and index buffers are made for the renderer directly (no Direct3D 9 device call; their old interface traps)"
        );
    }
}

/// The stepped threads' time slice counted for the device call a native creation stands in for (the
/// function at `device`'s vtable `slot`), as `Engine::call` counts a call by address: so a stepped
/// run hands over between threads where it does without the native resources (and a run with
/// them repeats the run without; nothing with real threads).
pub(super) fn old_call_step(e: &mut Engine, device: u32, slot: u32) {
    let at = e.mem.u32(e.mem.u32(device).wrapping_add(slot));
    e.typed_slice_step(at);
}

/// [`old_call_step`] for a native object's own slot `slot` (`AddRef` 1, `Release` 2, a buffer's
/// `Lock` 11, `Unlock` 12, `GetDesc` 13): the function its own kind's table holds there (what the
/// call reached before). Only stepped threads count a slice (the object is looked up then): with
/// real threads a buffer's many locks a frame read nothing here.
#[inline]
fn own_slot_step(e: &mut Engine, object: u32, slot: u32) {
    if e.slice_hook.is_none() {
        return;
    }
    if let Some(code) = resources(e).objects.get(&object).map(|o| o.code) {
        e.typed_slice_step(code + 4 * slot);
    }
}

/// A native object's count raised (its `AddRef`): the count after.
fn native_add_ref(e: &mut Engine, object: u32) -> u32 {
    // The device lock first: the step looks the object up in the layer's state (REVIEW-1303 medium
    // 1), taken as the device entry takes it (REVIEW-1319 low 3).
    let _device = engine_core::real_threads::device_call_guard(e);
    // A native texture or texture's level (PR 4.3): its own count.
    if let Some(count) = super::d3d9device::native_texture::add_ref(e, object, true) {
        return count;
    }
    own_slot_step(e, object, 1);
    add_ref_counted(e, object)
}

/// [`native_add_ref`]'s work, as [`lock_counted`].
fn add_ref_counted(e: &mut Engine, object: u32) -> u32 {
    resources(e).native.add_refs += 1;
    add_ref(e, Ptr::new(object))
}

/// A native object's count given back (its `Release`): as [`release`].
fn native_release(e: &mut Engine, object: u32) -> u32 {
    let _device = engine_core::real_threads::device_call_guard(e);
    if let Some(count) = super::d3d9device::native_texture::release(e, object, true) {
        return count;
    }
    own_slot_step(e, object, 2);
    release_counted(e, object)
}

/// [`native_release`]'s work, as [`lock_counted`].
fn release_counted(e: &mut Engine, object: u32) -> u32 {
    resources(e).native.releases += 1;
    release(e, Ptr::new(object))
}

/// A creation of kind `kind` ([`NATIVE_KIND_NAMES`]: 0 a vertex shader, 1 a pixel shader, 2 a
/// declaration, 3 a vertex buffer, 4 an index buffer, 5 a texture, 6 a cube texture) through the
/// device's slot: while the run makes
/// them natively, counted for the log and its caller named the first time (what still makes them
/// the old way). Textures and cube textures only while they are made natively too
/// (`NV_NATIVE_TEXTURES`, off by default: [`engine_core::native_draw::textures_on`]).
#[inline]
pub(super) fn old_way(e: &mut Engine, kind: usize) {
    use super::d3d9device::native_texture::{KIND_CUBE, KIND_TEXTURE};
    let on = if kind == KIND_TEXTURE || kind == KIND_CUBE {
        engine_core::native_draw::textures_on(e)
    } else {
        engine_core::native_draw::resources_on(e)
    };
    if on {
        old_way_named(e, kind);
    }
}

#[cold]
#[inline(never)]
fn old_way_named(e: &mut Engine, kind: usize) {
    let mut top = e.call_stack.iter().rev().copied();
    let key = [0; OLD_WAY_FRAMES].map(|_| top.next().unwrap_or(0));
    let chain: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(12)
        .map(|a| format!("{a:08x}"))
        .collect();
    let n = &mut resources(e).native;
    n.old_way[kind] += 1;
    if n.named.len() < OLD_WAY_NAMED && !n.named.contains(&key) {
        n.named.push(key);
        eprintln!(
            "NV_NATIVE_DRAW: a {} made the old way (the device's slot), called from {}",
            NATIVE_KIND_NAMES[kind],
            chain.join(" < ")
        );
    }
}

/// Tests: what the native resources did: made by kind ([`NATIVE_KIND_NAMES`]), counts raised, given
/// back, objects gone, made the old way by kind.
#[cfg(test)]
pub(super) fn native_counts_for_tests(
    e: &mut Engine,
) -> ([u64; NATIVE_KINDS], u64, u64, u64, [u64; NATIVE_KINDS]) {
    let n = &resources(e).native;
    (n.made, n.add_refs, n.releases, n.gone, n.old_way)
}

/// Tests: the native buffers' locks, unlocks and descriptions through the layer.
#[cfg(test)]
pub(super) fn native_buffer_calls_for_tests(e: &mut Engine) -> [u64; 3] {
    let n = &resources(e).native;
    [n.locks, n.unlocks, n.descs]
}

/// Tests: the native textures' and levels' locks and their other calls through the layer.
#[cfg(test)]
pub(super) fn native_texture_calls_for_tests(e: &mut Engine) -> [u64; 2] {
    let n = &resources(e).native;
    [n.texture_locks, n.texture_calls]
}

/// The log's line of the native resources (with each report of the sections, which writes it):
/// `None` before the first made either way.
pub(super) fn native_report(r: &Resources) -> Option<String> {
    let n = &r.native;
    if n.made == [0; NATIVE_KINDS] && n.old_way == [0; NATIVE_KINDS] {
        return None;
    }
    Some(format!(
        "NV_NATIVE_DRAW: resources made natively since the start [vertex shaders, pixel shaders, declarations, vertex buffers, index buffers, textures, cube textures] {:?}; {} counts raised and {} given back through the layer, {} native objects gone, {} alive (but textures); buffers' locks, unlocks and descriptions through the layer [{}, {}, {}]; textures' level locks and other calls through the layer [{}, {}]; made the old way {:?}",
        n.made,
        n.add_refs,
        n.releases,
        n.gone,
        r.objects.values().filter(|o| o.native).count(),
        n.locks,
        n.unlocks,
        n.descs,
        n.texture_locks,
        n.texture_calls,
        n.old_way,
    ))
}

thread_local! {
    /// Whether a [`trap`] stops the run on this thread whatever `NV_NATIVE_DRAW_CHECK` says:
    /// `Some(true)` in this crate's tests (their default), `Some(false)` where a test checks the
    /// forwards a player's run takes (REVIEW-1319 low 2), `None` the run's own answer.
    static TRAP_STOPS: std::cell::Cell<Option<bool>> =
        const { std::cell::Cell::new(if cfg!(test) { Some(true) } else { None }) };
}

/// Tests: whether a trap stops the run on this thread ([`TRAP_STOPS`]).
#[cfg(test)]
pub(super) fn trap_stops_for_tests(stops: Option<bool>) {
    TRAP_STOPS.with(|t| t.set(stops));
}

/// Tests: the callers [`trap`] named in the log so far (slot and four guest frames).
#[cfg(test)]
pub(super) fn traps_named_for_tests() -> Vec<(usize, [u32; 4])> {
    TRAPS_NAMED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// A native object's trapping table's slot `slot` was called: code that still treats it as a
/// Direct3D 9 object. Stage 4's proof: with `NV_NATIVE_DRAW_CHECK` (the game check runs) and in this
/// crate's tests the run stops, the caller named. Otherwise (REVIEW-1303 nit 3: a path a census
/// missed must not crash a player's game) each caller is named once in the log and the call goes
/// on to what the object's old slot did ([`trap_forward`]): `Some(answer)`; `None` for a slot the
/// old object does not provide either, which stops the run as the old object's open slot did: a
/// buffer's private data and priority (4 to 8), and every slot past a shader's or a declaration's
/// five (REVIEW-1319 low 2: the table has a buffer's 14, and the old shader table nothing there).
#[cold]
#[inline(never)]
fn trap(e: &mut Engine, this: Ptr, slot: usize) -> Option<()> {
    // A native texture, cube texture or texture's level (PR 4.3) by its table, before the look-up.
    let texture = super::d3d9device::native_texture::native_kind(e, this.addr());
    let (kind, slots): (&str, &[&str]) = match texture {
        Some(t) => (t.name(), t.slots()),
        None => match resources(e).objects.get(&this.addr()).map(|o| o.code) {
            Some(VERTEX_SHADER_CODE) => ("vertex shader", &SHADER_SLOTS),
            Some(PIXEL_SHADER_CODE) => ("pixel shader", &SHADER_SLOTS),
            Some(DECLARATION_CODE) => ("vertex declaration", &DECLARATION_SLOTS),
            Some(VERTEX_BUFFER_CODE) => ("vertex buffer", &BUFFER_SLOTS),
            Some(INDEX_BUFFER_CODE) => ("index buffer", &BUFFER_SLOTS),
            _ => ("object (gone)", &BUFFER_SLOTS),
        },
    };
    let name = slots.get(slot).copied().unwrap_or("past its interface");
    let chain: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(14)
        .map(|a| format!("{a:08x}"))
        .collect();
    let line = format!(
        "NV_NATIVE_DRAW: TRAP: a native {kind} ({:08x}) reached through its old Direct3D 9 interface ({}, slot {:#x}) on thread {}, called from {}",
        this.addr(),
        name,
        4 * slot,
        e.thread_index(),
        chain.join(" < ")
    );
    let gone = kind == "object (gone)";
    let buffer = slots.len() == BUFFER_SLOTS.len();
    let provided = match texture {
        Some(t) => t.provided(slot),
        None => slot < slots.len() && !(buffer && (4..=8).contains(&slot)),
    };
    let stops = TRAP_STOPS
        .with(std::cell::Cell::get)
        .unwrap_or_else(engine_core::native_draw::check_on);
    if stops || gone || !provided {
        eprintln!("{line}");
        panic!("{line}");
    }
    let mut top = e.call_stack.iter().rev().copied();
    let key = (slot, [0; 4].map(|_| top.next().unwrap_or(0)));
    let mut named = TRAPS_NAMED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if named.len() < TRAPS_NAMED_MAX && !named.contains(&key) {
        named.push(key);
        eprintln!("{line} (named once; the call goes on as the old slot's)");
    }
    Some(())
}

/// The callers [`trap`] named in the log (slot and four guest frames), for the process.
static TRAPS_NAMED: std::sync::Mutex<Vec<(usize, [u32; 4])>> = std::sync::Mutex::new(Vec::new());

/// A declaration's slots (its fifth is `GetDeclaration`, REVIEW-1303 nit 3).
const DECLARATION_SLOTS: [&str; 5] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "GetDevice",
    "GetDeclaration",
];

/// What the old slot did, after a [`trap`] that let the call go on. The device lock first: the
/// trap looks the object up in the layer's state, and the slot's work reaches it (as REVIEW-1303
/// medium 1's `AddRef` and `Release`), held through the forward. The time slice is not counted
/// again (REVIEW-1319 low 2): the vtable call that reached the trap counted it once, as the vtable
/// call of the old slot did, so a forward takes the layer's work without its own step.
pub(super) fn trap_forward(
    e: &mut Engine,
    this: Ptr,
    slot: usize,
    forward: impl FnOnce(&mut Engine) -> u32,
) -> u32 {
    let _device = engine_core::real_threads::device_guard(e);
    if trap(e, this, slot).is_none() {
        unreachable!("the trap stops the run");
    }
    forward(e)
}

fn trap_query_interface(e: &mut Engine, this: Ptr, iid: u32, out: u32) -> u32 {
    trap_forward(e, this, 0, |e| {
        super::d3d9device::native_texture::query_interface(e, this, iid, out)
            .unwrap_or_else(|| query_interface(e, this, Ptr::new(iid), Ptr::new(out)))
    })
}

fn trap_add_ref(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 1, |e| {
        super::d3d9device::native_texture::add_ref(e, this.addr(), false)
            .unwrap_or_else(|| add_ref_counted(e, this.addr()))
    })
}

fn trap_release(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 2, |e| {
        super::d3d9device::native_texture::release(e, this.addr(), false)
            .unwrap_or_else(|| release_counted(e, this.addr()))
    })
}

fn trap_get_device(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    trap_forward(e, this, 3, |e| {
        super::d3d9device::native_texture::get_device(e, this, out)
            .unwrap_or_else(|| get_device(e, this, Ptr::new(out)))
    })
}

/// Slot 4: a shader's `GetFunction`, a declaration's `GetDeclaration`; a buffer's
/// `SetPrivateData` (not provided: the trap stops the run).
fn trap_get_bytes(e: &mut Engine, this: Ptr, data: u32, size: u32) -> u32 {
    trap_forward(e, this, 4, |e| {
        get_bytes(e, this, Ptr::new(data), Ptr::new(size))
    })
}

// A buffer's slots 5 to 13 (PR 4.2): `GetPrivateData` to `GetPriority` (not provided by the old
// buffer either: the trap stops the run), `PreLoad`, `GetType`, `Lock`, `Unlock`, `GetDesc`. A
// shader's or a declaration's slots end at 4: the trap stops the run at any of these.

fn trap_5(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 5, |_| unreachable!("not provided"))
}

fn trap_6(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 6, |_| unreachable!("not provided"))
}

fn trap_7(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 7, |_| unreachable!("not provided"))
}

fn trap_8(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 8, |_| unreachable!("not provided"))
}

fn trap_9(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 9, |e| {
        pre_load(e, this);
        0
    })
}

fn trap_10(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 10, |e| get_type(e, this))
}

fn trap_lock(e: &mut Engine, this: Ptr, offset: u32, size: u32, out: u32, flags: u32) -> u32 {
    trap_forward(e, this, 11, |e| {
        lock_counted(e, this.addr(), offset, size, out, flags)
    })
}

fn trap_unlock(e: &mut Engine, this: Ptr) -> u32 {
    trap_forward(e, this, 12, |e| unlock_counted(e, this.addr()))
}

fn trap_get_desc(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    trap_forward(e, this, 13, |e| desc_counted(e, this.addr(), out))
}

/// `QueryInterface(iid, out)`: `IUnknown`, and for buffers `IDirect3DResource9` and their own
/// interface, for shaders and declarations their own: the object, counted; others
/// `E_NOINTERFACE` with a null out.
fn query_interface(e: &mut Engine, this: Ptr, iid: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let ids: &[[u8; 16]] = match object(e, this).code {
        VERTEX_BUFFER_CODE => &[IID_IUNKNOWN, IID_RESOURCE9, IID_VERTEX_BUFFER9],
        INDEX_BUFFER_CODE => &[IID_IUNKNOWN, IID_RESOURCE9, IID_INDEX_BUFFER9],
        VERTEX_SHADER_CODE => &[IID_IUNKNOWN, IID_VERTEX_SHADER9],
        PIXEL_SHADER_CODE => &[IID_IUNKNOWN, IID_PIXEL_SHADER9],
        _ => &[IID_IUNKNOWN, IID_DECLARATION9],
    };
    if iid_is(e, iid, ids) {
        add_ref(e, this);
        e.mem.set_u32(out.addr(), this.addr());
        return D3D_OK;
    }
    e.mem.set_u32(out.addr(), 0);
    E_NOINTERFACE
}

fn add_ref(e: &mut Engine, this: Ptr) -> u32 {
    let o = object(e, this);
    o.references += 1;
    o.references
}

/// `Release()`: the last reference frees the object (a buffer's memory too) and releases the
/// device's reference it held.
fn release(e: &mut Engine, this: Ptr) -> u32 {
    let o = object(e, this);
    o.references -= 1;
    let (left, bound) = (o.references, o.bound);
    if left == 0 && bound == 0 {
        destroy(e, this);
    }
    left
}

/// The device lets go of a binding of `this`; the object goes once neither the program nor the
/// device holds it.
fn unbind(e: &mut Engine, this: Ptr) {
    let o = object(e, this);
    o.bound -= 1;
    if o.bound == 0 && o.references == 0 {
        destroy(e, this);
    }
}

/// Whether `object` is a live object of this module (tests).
#[cfg(test)]
pub(super) fn alive(e: &mut Engine, object: u32) -> bool {
    resources(e).objects.contains_key(&object)
}

pub(super) fn destroy(e: &mut Engine, this: Ptr) {
    // On the drawing side of an open cut the object waits for the join (`super::d3d9draw`).
    let objects = &mut device!(e).device_objects;
    if super::d3d9draw::drawing_side(&objects.draw) {
        objects.draw.ending.push(this.addr());
        return;
    }
    {
        let o = resources(e)
            .objects
            .remove(&this.addr())
            .expect("the object");
        if o.native {
            resources(e).native.gone += 1;
        }
        if let Kind::Buffer { bits, staging, .. } = o.kind {
            e.mem.free(bits);
            // A buffer destroyed while locked: its staging block goes with it.
            e.mem.free(staging);
        }
        super::d3d9real::forget(e, this.addr());
        e.mem.free(this.addr());
        device_release(e, Ptr::new(o.device));
    }
}

/// `GetDevice(out)`: the object's device, counted.
fn get_device(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let owner = object(e, this).device;
    device_add_ref(e, Ptr::new(owner));
    e.mem.set_u32(out.addr(), owner);
    D3D_OK
}

/// `PreLoad()`: a hint about managed resources; nothing to do here.
fn pre_load(_e: &mut Engine, _this: Ptr) {}

/// `GetType()`: `D3DRTYPE_VERTEXBUFFER` or `D3DRTYPE_INDEXBUFFER`.
fn get_type(e: &mut Engine, this: Ptr) -> u32 {
    match object(e, this).code {
        VERTEX_BUFFER_CODE => D3DRTYPE_VERTEXBUFFER,
        _ => D3DRTYPE_INDEXBUFFER,
    }
}

/// `Lock(offset, size, data out, flags)`: the address of byte `offset` of the buffer's memory;
/// size 0 (with offset 0) locks the whole buffer. A range past the end or a null out answers
/// `D3DERR_INVALIDCALL`. Buffers may be locked more than once; each lock needs its `Unlock`.
/// The flags (`D3DLOCK_DISCARD`, `D3DLOCK_NOOVERWRITE`, ...) change nothing here: the bytes are
/// the buffer's and stay. A buffer kept outside the game's memory (`Kind::Buffer`'s `kept`) is
/// handed out in a staging block, one for all its open locks.
/// `D3DLOCK_READONLY`, `D3DLOCK_DISCARD`, `D3DLOCK_NOOVERWRITE`.
const D3DLOCK_READONLY: u32 = 0x10;
const D3DLOCK_DISCARD: u32 = 0x2000;
const D3DLOCK_NOOVERWRITE: u32 = 0x1000;

fn lock(e: &mut Engine, this: Ptr, offset: u32, size: u32, out: Ptr, flags: u32) -> u32 {
    if super::d3d9draw::drawing_side(&device!(e).device_objects.draw) {
        return lock_drawing(e, this, offset, size, out, flags);
    }
    // A lock that reads the buffer (neither DISCARD nor NOOVERWRITE, as the game's buffer manager
    // reads it) during a cut.
    if super::d3d9draw::any_cut() && flags & (D3DLOCK_DISCARD | D3DLOCK_NOOVERWRITE) == 0 {
        main_lock_during_cut(e, this);
    }
    let model = lock_model(e, this, offset, size, out);
    // A read-only lock writes nothing: the drawing side's bytes there still come first.
    if super::d3d9draw::any_cut() && model == D3D_OK && flags & D3DLOCK_READONLY == 0 {
        note_main_lock(e, this, offset, size);
    }
    super::d3d9real::buffer_locked(e, this.addr(), offset, size, flags, model);
    let _ = flags;
    model
}

fn lock_model(e: &mut Engine, this: Ptr, offset: u32, size: u32, out: Ptr) -> u32 {
    let o = object(e, this);
    let Kind::Buffer {
        desc,
        bits,
        locks,
        staging,
        ..
    } = &mut o.kind
    else {
        unreachable!("Lock is a buffer's slot")
    };
    let length = desc[4];
    if out.is_null() || u64::from(offset) + u64::from(size) > u64::from(length) {
        return D3DERR_INVALIDCALL;
    }
    *locks += 1;
    let base = if *bits != 0 {
        *bits
    } else if *locks > 1 {
        *staging
    } else {
        stage_buffer(e, this, length)
    };
    e.mem.set_u32(out.addr(), base + offset);
    D3D_OK
}

/// `Unlock()`: closes a lock; a buffer not locked answers `D3DERR_INVALIDCALL`. (`NV_D3D9=real`)
/// the lock's range goes to the real buffer; the last unlock of a buffer kept outside the
/// game's memory takes its staging block's bytes back ([`unstage_buffer`]).
fn unlock(e: &mut Engine, this: Ptr) -> u32 {
    if super::d3d9draw::drawing_side(&device!(e).device_objects.draw) {
        return unlock_drawing(e, this);
    }
    let o = object(e, this);
    let Kind::Buffer {
        locks,
        bits,
        desc,
        staging,
        ..
    } = &mut o.kind
    else {
        unreachable!("Unlock is a buffer's slot")
    };
    if *locks == 0 {
        return D3DERR_INVALIDCALL;
    }
    *locks -= 1;
    let last = *locks == 0;
    let block = if last {
        std::mem::take(staging)
    } else {
        *staging
    };
    let (memory, length) = (if block != 0 { block } else { *bits }, desc[4]);
    super::d3d9real::buffer_unlocked(e, this.addr(), memory, length, D3D_OK);
    if last && block != 0 {
        unstage_buffer(e, this, block, length);
    }
    let _ = memory;
    D3D_OK
}

/// The host bytes of a buffer kept outside the game's memory, mutable.
fn kept_of(e: &mut Engine, this: Ptr) -> &mut Vec<u8> {
    match &mut object(e, this).kind {
        Kind::Buffer {
            kept: Some(bytes), ..
        } => bytes,
        _ => unreachable!("a buffer kept outside the game's memory"),
    }
}

/// The first open lock of a buffer kept outside the game's memory: a staging block of the game's
/// memory (zeroed, the buffer's `length`) takes the buffer's bytes; its address, kept until the
/// last unlock.
fn stage_buffer(e: &mut Engine, this: Ptr, length: u32) -> u32 {
    let block = e.mem.alloc(length);
    let o = device!(e)
        .device_objects
        .resources
        .objects
        .get_mut(&this.addr())
        .expect("the buffer");
    let Kind::Buffer {
        kept: Some(bytes),
        staging,
        ..
    } = &mut o.kind
    else {
        unreachable!("a buffer kept outside the game's memory")
    };
    *staging = block;
    // Zero until written: the block is zeroed.
    if !bytes.is_empty() {
        e.mem.write(block, bytes);
    }
    block
}

/// The last unlock of a buffer kept outside the game's memory: the staging block's bytes are kept
/// in host memory, and the block waits for the next `Present` to be freed
/// (`super::d3d9device::wait_for_present`). With `NV_D3D9_BUFFERS=check` the kept bytes are
/// compared with the block, and the block compared again when it is freed.
fn unstage_buffer(e: &mut Engine, this: Ptr, block: u32, length: u32) {
    let check = buffer_store(e) == Store::Check;
    let o = device!(e)
        .device_objects
        .resources
        .objects
        .get_mut(&this.addr())
        .expect("the buffer");
    let Kind::Buffer {
        kept: Some(bytes), ..
    } = &mut o.kind
    else {
        unreachable!("a buffer kept outside the game's memory")
    };
    bytes.resize(length as usize, 0);
    e.mem.read(block, bytes);
    let held = if check {
        check_buffer_round_trip(e, this, block, length)
    } else {
        Vec::new()
    };
    wait_for_present(e, (block, this.addr(), length, held, true));
}

/// `NV_D3D9_BUFFERS=check`, at a last unlock: the bytes the buffer keeps compared with the
/// staging block; the block's bytes, to compare again when it is freed.
fn check_buffer_round_trip(e: &mut Engine, this: Ptr, block: u32, length: u32) -> Vec<u8> {
    let held = e.mem.bytes(block, length);
    let same = *kept_of(e, this) == held;
    let r = resources(e);
    r.round_trips[usize::from(!same)] += 1;
    r.round_trip_bytes += u64::from(length);
    let [same_count, differ] = r.round_trips;
    let mb = r.round_trip_bytes >> 20;
    if !same {
        eprintln!(
            "NV_D3D9_BUFFERS=check: the buffer {:#x} kept other bytes than its lock handed back \
             ({length} bytes)",
            this.addr()
        );
    }
    if (same_count + differ) % 2000 == 0 {
        let (mut host, mut guest) = ([0u64; 2], [0u64; 2]);
        for o in resources(e).objects.values() {
            if let Kind::Buffer { desc, kept, .. } = &o.kind {
                let count = if kept.is_some() {
                    &mut host
                } else {
                    &mut guest
                };
                count[0] += 1;
                count[1] += u64::from(desc[4]);
            }
        }
        eprintln!(
            "NV_D3D9_BUFFERS=check: {} last unlocks ({mb} MB) compared with what the buffers \
             keep: {differ} differ; buffers now in host memory {} ({} MB), in the game's memory \
             {} ({} MB, dynamic)",
            same_count + differ,
            host[0],
            host[1] >> 20,
            guest[0],
            guest[1] >> 20
        );
    }
    held
}

/// `GetDesc(out)`: `D3DVERTEXBUFFER_DESC` (6 words) or `D3DINDEXBUFFER_DESC` (5 words).
fn buffer_get_desc(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let Kind::Buffer { desc, .. } = object(e, this).kind.clone() else {
        unreachable!("GetDesc is a buffer's slot")
    };
    for (i, word) in desc.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *word);
    }
    D3D_OK
}

/// `GetFunction(data, size)` / `GetDeclaration(elements, count)`: with a null data pointer the
/// size (in bytes; for a declaration the element count) is written; otherwise the bytes are
/// copied when the size given is enough, else `D3DERR_INVALIDCALL`.
fn get_bytes(e: &mut Engine, this: Ptr, data: Ptr, size: Ptr) -> u32 {
    if size.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let (bytes, unit) = match object(e, this).kind.clone() {
        Kind::Shader { tokens } => (tokens, 1),
        Kind::Declaration { elements } => (elements, 8),
        Kind::Buffer { .. } => unreachable!("a shader's or declaration's slot"),
    };
    let count = bytes.len() as u32 / unit;
    if data.is_null() {
        e.mem.set_u32(size.addr(), count);
        return D3D_OK;
    }
    if e.mem.u32(size.addr()) < count {
        return D3DERR_INVALIDCALL;
    }
    e.mem.write(data.addr(), &bytes);
    D3D_OK
}

/// Replaces a held object word: the new one counted, the old one released. The same object
/// again changes nothing (counted once more and released once, it stays).
fn hold(e: &mut Engine, old: u32, new: u32) {
    if old == new {
        return;
    }
    if new != 0 {
        object(e, Ptr::new(new)).bound += 1;
    }
    if old != 0 {
        unbind(e, Ptr::new(old));
    }
}

/// The object `new` (0 for none) when it is one of this module's objects of kind `code`
/// (`Err` when it is not), looked up once for both the check and the count [`hold`] adds.
pub(super) fn checked(
    objects: &mut engine_core::AddrMap<u32, Object>,
    new: u32,
    code: u32,
) -> Result<Option<&mut Object>, ()> {
    if new == 0 {
        return Ok(None);
    }
    match objects.get_mut(&new) {
        Some(o) if o.code == code => Ok(Some(o)),
        _ => Err(()),
    }
}

/// The object words of the bindings [`bind`] replaces.
#[derive(Clone, Copy)]
enum Held {
    Indices,
    Declaration,
    VertexShader,
    PixelShader,
}

/// Binds `new` (0 for none) in the bindings' word `which`: an object that is not of kind `code`
/// answers `D3DERR_INVALIDCALL`; else the word is replaced and [`hold`] counts the new object
/// and releases the old one, with one lookup of the new object and of the bindings.
fn bind(e: &mut Engine, this: Ptr, new: u32, code: u32, which: Held) -> u32 {
    mark(
        e,
        match which {
            Held::Indices => super::d3d9draw::Key::Indices,
            Held::Declaration => super::d3d9draw::Key::Declaration,
            Held::VertexShader => super::d3d9draw::Key::VertexShader,
            Held::PixelShader => super::d3d9draw::Key::PixelShader,
        },
    );
    let device_objects = &mut device!(e).device_objects;
    let drawing = super::d3d9draw::drawing_side(&device_objects.draw);
    let Resources {
        objects,
        bindings,
        draw_bindings,
        ..
    } = &mut device_objects.resources;
    let b = bindings_in(if drawing { draw_bindings } else { bindings }, this.addr());
    let word = match which {
        Held::Indices => &mut b.indices,
        Held::Declaration => &mut b.declaration,
        Held::VertexShader => &mut b.vertex_shader,
        Held::PixelShader => &mut b.pixel_shader,
    };
    // The object the word holds already: it is of kind `code` (checked when it was bound, and a
    // bound object lives on), so nothing changes, as below, without looking it up. A declaration
    // set is the layout in force from now on (the same one set again too).
    let layout = matches!(which, Held::Declaration);
    if *word == new {
        b.fvf_last &= !layout;
        return D3D_OK;
    }
    let Ok(held) = checked(objects, new, code) else {
        return D3DERR_INVALIDCALL;
    };
    let old = std::mem::replace(word, new);
    b.fvf_last &= !layout;
    if old != new {
        if let Some(o) = held {
            o.bound += 1;
        }
        if old != 0 {
            unbind(e, Ptr::new(old));
        }
    }
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetStreamSource (vtable +0x190)
/// `SetStreamSource(stream, buffer, offset, stride)`: the device holds the vertex buffer
/// (counted) with its offset and stride for the stream, releasing the one it held; null clears
/// the stream. A stream past 15 or an object that is no vertex buffer answers
/// `D3DERR_INVALIDCALL`.
pub(super) fn set_stream_source(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> u32 {
    if stream >= STREAMS {
        return D3DERR_INVALIDCALL;
    }
    mark(e, super::d3d9draw::Key::Stream(stream));
    let device_objects = &mut device!(e).device_objects;
    let drawing = super::d3d9draw::drawing_side(&device_objects.draw);
    let Resources {
        objects,
        bindings,
        draw_bindings,
        ..
    } = &mut device_objects.resources;
    let b = bindings_in(if drawing { draw_bindings } else { bindings }, this.addr());
    // The buffer the stream holds already: it is a vertex buffer (checked when it was bound, and
    // a bound buffer lives on), so only the offset and stride change, as below, without looking
    // the buffer up.
    if buffer != 0 {
        if let Some(held) = b.streams.get_mut(&stream).filter(|s| s.0 == buffer) {
            *held = (buffer, offset, stride);
            if !b.empty_strides.is_empty() {
                b.empty_strides.remove(&stream);
            }
            return D3D_OK;
        }
    }
    let Ok(held) = checked(objects, buffer, VERTEX_BUFFER_CODE) else {
        return D3DERR_INVALIDCALL;
    };
    if !b.empty_strides.is_empty() {
        b.empty_strides.remove(&stream);
    }
    let old = if buffer != 0 {
        b.streams.insert(stream, (buffer, offset, stride))
    } else {
        b.streams.remove(&stream)
    }
    .map_or(0, |o| o.0);
    // As [`hold`], with the buffer looked up once.
    if old != buffer {
        if let Some(o) = held {
            o.bound += 1;
        }
        if old != 0 {
            unbind(e, Ptr::new(old));
        }
    }
    D3D_OK
}

/// `GetStreamSource(stream, buffer out, offset out, stride out)`: what the stream holds (the
/// buffer counted), or null and zeros.
pub(super) fn get_stream_source(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    buffer: Ptr,
    offset: Ptr,
    stride: Ptr,
) -> u32 {
    if stream >= STREAMS || buffer.is_null() || offset.is_null() || stride.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let (held, at, step) = bindings(e, this)
        .streams
        .get(&stream)
        .copied()
        .unwrap_or((0, 0, 0));
    if held != 0 {
        add_ref(e, Ptr::new(held));
    }
    let step = if held == 0 {
        bindings(e, this)
            .empty_strides
            .get(&stream)
            .copied()
            .unwrap_or(step)
    } else {
        step
    };
    e.mem.set_u32(buffer.addr(), held);
    e.mem.set_u32(offset.addr(), at);
    e.mem.set_u32(stride.addr(), step);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetIndices (vtable +0x1A0)
/// `SetIndices(buffer)`: the device holds the index buffer (counted), releasing the one it
/// held; an object that is no index buffer answers `D3DERR_INVALIDCALL`.
pub(super) fn set_indices(e: &mut Engine, this: Ptr, buffer: u32) -> u32 {
    bind(e, this, buffer, INDEX_BUFFER_CODE, Held::Indices)
}

/// `GetIndices(out)`: the index buffer held (counted), or null.
pub(super) fn get_indices(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let held = bindings(e, this).indices;
    if held != 0 {
        add_ref(e, Ptr::new(held));
    }
    e.mem.set_u32(out.addr(), held);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetVertexDeclaration (vtable +0x15C)
/// `SetVertexDeclaration(declaration)`: held (counted), the old one released; another kind of
/// object answers `D3DERR_INVALIDCALL`.
pub(super) fn set_vertex_declaration(e: &mut Engine, this: Ptr, declaration: u32) -> u32 {
    // The declaration is the layout in force now (the same one set again too): [`bind`] says so.
    bind(e, this, declaration, DECLARATION_CODE, Held::Declaration)
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::GetVertexDeclaration (vtable +0x160)
/// `GetVertexDeclaration(out)`: the declaration held (counted), or null.
pub(super) fn get_vertex_declaration(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let held = bindings(e, this).declaration;
    if held != 0 {
        add_ref(e, Ptr::new(held));
    }
    e.mem.set_u32(out.addr(), held);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetFVF (vtable +0x164)
/// `SetFVF(fvf)`: kept. (Direct3D replaces the declaration by one made from the FVF; that
/// implicit declaration is not modelled yet, so a `GetVertexDeclaration` after it is not
/// provided.)
pub(super) fn set_fvf(e: &mut Engine, this: Ptr, fvf: u32) -> u32 {
    mark(e, super::d3d9draw::Key::Fvf);
    let b = bindings(e, this);
    b.fvf = fvf;
    b.fvf_last = true;
    D3D_OK
}

/// `GetFVF(out)`: the FVF set (0 until one is).
pub(super) fn get_fvf(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let fvf = bindings(e, this).fvf;
    e.mem.set_u32(out.addr(), fvf);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetVertexShader (vtable +0x170)
/// `SetVertexShader(shader)`: held (counted), the old one released; null is the fixed-function
/// pipeline; another kind of object answers `D3DERR_INVALIDCALL`.
pub(super) fn set_vertex_shader(e: &mut Engine, this: Ptr, shader: u32) -> u32 {
    bind(e, this, shader, VERTEX_SHADER_CODE, Held::VertexShader)
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetPixelShader (vtable +0x1AC)
/// `SetPixelShader(shader)`: as [`set_vertex_shader`].
pub(super) fn set_pixel_shader(e: &mut Engine, this: Ptr, shader: u32) -> u32 {
    bind(e, this, shader, PIXEL_SHADER_CODE, Held::PixelShader)
}

/// `GetVertexShader(out)` / `GetPixelShader(out)` (by `pixel`): the shader held (counted), or
/// null.
fn get_shader(e: &mut Engine, this: Ptr, out: Ptr, pixel: bool) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let b = bindings(e, this);
    let held = if pixel {
        b.pixel_shader
    } else {
        b.vertex_shader
    };
    if held != 0 {
        add_ref(e, Ptr::new(held));
    }
    e.mem.set_u32(out.addr(), held);
    D3D_OK
}

pub(super) fn get_vertex_shader(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    get_shader(e, this, out, false)
}

pub(super) fn get_pixel_shader(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    get_shader(e, this, out, true)
}

/// The register count kept for a constant kind (0..2 vertex float, int, bool; 3..5 pixel).
pub(super) fn registers(kind: u8) -> u32 {
    match kind {
        0 => VERTEX_FLOAT_REGISTERS,
        3 => PIXEL_FLOAT_REGISTERS,
        1 | 4 => INT_REGISTERS,
        _ => BOOL_REGISTERS,
    }
}

/// `Set*ShaderConstant{F,I,B}(start, data, count)`: the registers `start..start + count` take
/// 4 words each (one for booleans) from `data`; a range past the registers or a null `data`
/// answers `D3DERR_INVALIDCALL`.
fn set_constants(e: &mut Engine, this: Ptr, kind: u8, start: u32, data: Ptr, count: u32) -> u32 {
    if data.is_null() || u64::from(start) + u64::from(count) > u64::from(registers(kind)) {
        return D3DERR_INVALIDCALL;
    }
    let words = if kind % 3 == 2 { 1 } else { 4 };
    let first = usize::from(kind) * CONSTANT_SLOTS + start as usize;
    // The range is at most 4 KB (256 registers of 4 words), so it touches at most two pages:
    // when both are mapped no read can fault, and the registers are read straight into the
    // device's bindings (no copy of the range, no 4 KB buffer to clear per call).
    let last = data
        .addr()
        .checked_add((4 * words * count).saturating_sub(1));
    if last.is_some_and(|last| e.mem.is_mapped(data.addr()) && e.mem.is_mapped(last)) {
        let mem = &e.mem;
        let device_objects = &mut device!(e).device_objects;
        super::d3d9draw::main_set_constants(&mut device_objects.draw, first, count as usize);
        let b = bindings_in(
            side_list(&device_objects.draw, &mut device_objects.resources),
            this.addr(),
        );
        if b.constants.is_empty() {
            b.constants = vec![[0; 4]; 6 * CONSTANT_SLOTS];
            b.constants_set = vec![0; 6 * CONSTANT_SLOTS / 64];
        }
        let at = data.addr();
        let mut same = all_set(&b.constants_set, first, count as usize);
        let registers = &mut b.constants[first..first + count as usize];
        if words == 4 {
            for (i, value) in registers.iter_mut().enumerate() {
                let at = at + 16 * i as u32;
                let new = [
                    mem.u32(at),
                    mem.u32(at + 4),
                    mem.u32(at + 8),
                    mem.u32(at + 12),
                ];
                same &= *value == new;
                *value = new;
            }
        } else {
            for (i, value) in registers.iter_mut().enumerate() {
                let new = [mem.u32(at + 4 * i as u32), 0, 0, 0];
                same &= *value == new;
                *value = new;
            }
        }
        for slot in first..first + count as usize {
            b.constants_set[slot / 64] |= 1 << (slot % 64);
        }
        device_objects.resources.constants_repeat = same;
        return D3D_OK;
    }
    // Otherwise the registers are read first (a fault stops the run with the bindings as they
    // were), then stored with one lookup of the device's bindings.
    let mut values = [[0u32; 4]; CONSTANT_SLOTS];
    for (i, value) in values.iter_mut().enumerate().take(count as usize) {
        let at = data.addr() + 4 * words * i as u32;
        for (w, slot) in value.iter_mut().enumerate().take(words as usize) {
            *slot = e.mem.u32(at + 4 * w as u32);
        }
    }
    super::d3d9draw::main_set_constants(&mut device!(e).device_objects.draw, first, count as usize);
    let b = bindings(e, this);
    if b.constants.is_empty() {
        b.constants = vec![[0; 4]; 6 * CONSTANT_SLOTS];
        b.constants_set = vec![0; 6 * CONSTANT_SLOTS / 64];
    }
    let mut same = all_set(&b.constants_set, first, count as usize);
    for (i, value) in values.iter().enumerate().take(count as usize) {
        let slot = first + i;
        same &= b.constants[slot] == *value;
        b.constants[slot] = *value;
        b.constants_set[slot / 64] |= 1 << (slot % 64);
    }
    resources(e).constants_repeat = same;
    D3D_OK
}

/// A forwarded `Set*ShaderConstant{F,I,B}` ([`set_constants`], then the repeat test and
/// `super::d3d9real::set_constants`) in one pass over the device's state: the bindings found
/// once, the registers read into them and compared as there, and the command made from the
/// registers just stored, with no second look-up of the bindings, the repeat switch or the
/// stream. The same model state, answer and command as the two steps. `None` (nothing done)
/// when the switch is off or the range lies on an unmapped page (the two steps then run, and a
/// fault stops the run with the bindings as they were).
#[inline]
fn set_constants_one_pass(
    e: &mut Engine,
    this: Ptr,
    kind: u8,
    start: u32,
    data: Ptr,
    count: u32,
) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let crate::d3d9::DeviceState {
        device_objects,
        real,
        ..
    } = crate::device_mut(&mut e.device, held);
    if !one_pass_in(&mut device_objects.resources) {
        return None;
    }
    if data.is_null() || u64::from(start) + u64::from(count) > u64::from(registers(kind)) {
        // The model refuses it: nothing changes and nothing is sent.
        return Some(D3DERR_INVALIDCALL);
    }
    let words = if kind % 3 == 2 { 1 } else { 4 };
    let first = usize::from(kind) * CONSTANT_SLOTS + start as usize;
    let last = data
        .addr()
        .checked_add((4 * words * count).saturating_sub(1));
    if !last.is_some_and(|last| mem.is_mapped(data.addr()) && mem.is_mapped(last)) {
        return None;
    }
    // Read before the bindings are borrowed: `NV_D3D9_REPEATS` taken at the first set either way.
    let skip = super::d3d9device::skip_repeats_in(device_objects);
    super::d3d9draw::main_set_constants(&mut device_objects.draw, first, count as usize);
    let b = bindings_in(
        side_list(&device_objects.draw, &mut device_objects.resources),
        this.addr(),
    );
    if b.constants.is_empty() {
        b.constants = vec![[0; 4]; 6 * CONSTANT_SLOTS];
        b.constants_set = vec![0; 6 * CONSTANT_SLOTS / 64];
    }
    let at = data.addr();
    let mut same = all_set(&b.constants_set, first, count as usize);
    let registers = &mut b.constants[first..first + count as usize];
    if words == 4 {
        for (i, value) in registers.iter_mut().enumerate() {
            let at = at + 16 * i as u32;
            let new = [
                mem.u32(at),
                mem.u32(at + 4),
                mem.u32(at + 8),
                mem.u32(at + 12),
            ];
            same &= *value == new;
            *value = new;
        }
    } else {
        for (i, value) in registers.iter_mut().enumerate() {
            let new = [mem.u32(at + 4 * i as u32), 0, 0, 0];
            same &= *value == new;
            *value = new;
        }
    }
    for slot in first..first + count as usize {
        b.constants_set[slot / 64] |= 1 << (slot % 64);
    }
    // The two steps' `constants_repeat` is taken by the forwarding at once: it stays false here.
    if !(same && skip) {
        super::d3d9real::submit_constants(
            real,
            this.addr(),
            kind,
            start,
            count,
            &b.constants[first..first + count as usize],
        );
    }
    Some(D3D_OK)
}

/// Whether every register `first..first + count` was set before (its bit in `set`).
fn all_set(set: &[u64], first: usize, count: usize) -> bool {
    (first..first + count).all(|slot| {
        set.get(slot / 64)
            .is_some_and(|w| w & (1 << (slot % 64)) != 0)
    })
}

/// The registers `start..start + count` of a constant kind as the device's bindings hold them
/// (4 words each; a bool register's word first): what the last successful
/// `Set*ShaderConstant*` calls stored, read from the program's memory. `None` before the
/// device's first set.
pub(super) fn constant_registers<'a>(
    draw: &super::d3d9draw::DrawSide,
    resources: &'a Resources,
    device: u32,
    kind: u8,
    start: u32,
    count: u32,
) -> Option<&'a [[u32; 4]]> {
    let list = if super::d3d9draw::drawing_side(draw) {
        &resources.draw_bindings
    } else {
        &resources.bindings
    };
    let (_, b) = list.iter().find(|(d, _)| *d == device)?;
    let first = usize::from(kind) * CONSTANT_SLOTS + start as usize;
    b.constants.get(first..first + count as usize)
}

/// `Get*ShaderConstant{F,I,B}(start, data, count)`: the registers' words; a register never set
/// is not provided yet (its initial value).
fn get_constants(e: &mut Engine, this: Ptr, kind: u8, start: u32, data: Ptr, count: u32) -> u32 {
    if data.is_null() || u64::from(start) + u64::from(count) > u64::from(registers(kind)) {
        return D3DERR_INVALIDCALL;
    }
    let words = if kind % 3 == 2 { 1 } else { 4 };
    for i in 0..count {
        let slot = usize::from(kind) * CONSTANT_SLOTS + (start + i) as usize;
        let b = bindings(e, this);
        let set = b
            .constants_set
            .get(slot / 64)
            .is_some_and(|bits| bits & (1 << (slot % 64)) != 0);
        let Some(value) = set.then(|| b.constants[slot]) else {
            panic!(
                "a shader constant read before it was set (kind {kind}, register {}): not provided",
                start + i
            );
        };
        for (w, word) in value.iter().enumerate().take(words as usize) {
            e.mem
                .set_u32(data.addr() + 4 * (words * i + w as u32), *word);
        }
    }
    D3D_OK
}

macro_rules! constants {
    ($set:ident, $get:ident, $kind:expr) => {
        pub(super) fn $set(e: &mut Engine, this: Ptr, start: u32, data: Ptr, count: u32) -> u32 {
            set_constants(e, this, $kind, start, data, count)
        }
        pub(super) fn $get(e: &mut Engine, this: Ptr, start: u32, data: Ptr, count: u32) -> u32 {
            get_constants(e, this, $kind, start, data, count)
        }
    };
}
constants!(set_vertex_constant_f, get_vertex_constant_f, 0);
constants!(set_vertex_constant_i, get_vertex_constant_i, 1);
constants!(set_vertex_constant_b, get_vertex_constant_b, 2);
constants!(set_pixel_constant_f, get_pixel_constant_f, 3);
constants!(set_pixel_constant_i, get_pixel_constant_i, 4);
constants!(set_pixel_constant_b, get_pixel_constant_b, 5);

/// Whether the device has a buffer of its own in `D3DPOOL_DEFAULT` alive (`Reset` refuses then).
/// Under the device lock: its one caller is `d3d9device::default_pool_alive`, for `Reset`.
pub(super) fn default_pool_alive(e: &Engine, device: u32) -> bool {
    device_ref!(e)
        .device_objects
        .resources
        .objects
        .values()
        .any(|o| o.device == device && matches!(&o.kind, Kind::Buffer { desc, .. } if desc[3] == 0))
}

/// Releases what a device being destroyed binds.
pub(super) fn release_bindings(e: &mut Engine, device: u32) {
    let list = &mut resources(e).bindings;
    let Some(at) = list.iter().position(|(d, _)| *d == device) else {
        return;
    };
    let (_, b) = list.swap_remove(at);
    let held = b.streams.values().map(|s| s.0).chain([
        b.indices,
        b.declaration,
        b.vertex_shader,
        b.pixel_shader,
    ]);
    for object in held.collect::<Vec<_>>() {
        if object != 0 {
            unbind(e, Ptr::new(object));
        }
    }
}

impl super::d3d9device::Objects {
    /// Whether an object of this module still exists (tests).
    #[cfg(test)]
    pub(super) fn resources_hold(&self, object: u32) -> bool {
        self.resources.objects.contains_key(&object)
    }

    /// Where a buffer keeps its bytes (tests): "guest" or "host"; and `NV_D3D9_BUFFERS=check`'s
    /// last unlocks compared the same and differing.
    #[cfg(test)]
    pub(super) fn buffer_kept(&self, buffer: u32) -> (&'static str, [u64; 2]) {
        let kept = match &self.resources.objects[&buffer].kind {
            Kind::Buffer { kept: None, .. } => "guest",
            Kind::Buffer { kept: Some(_), .. } => "host",
            _ => "no buffer",
        };
        (kept, self.resources.round_trips)
    }
}

/// `D3DPT_POINTLIST` .. `D3DPT_TRIANGLEFAN` (`D3DPRIMITIVETYPE`).
const D3DPT_POINTLIST: u32 = 1;
const D3DPT_TRIANGLEFAN: u32 = 6;

/// What every draw needs before it can be answered: a scene, a primitive type, a vertex
/// declaration or FVF and stream 0. Nothing is drawn yet (the viewer draws), so a draw only
/// answers; a draw the documented semantics leave open here (outside a scene, without a
/// declaration or FVF or stream 0, an unknown primitive type) stops the run as not provided.
/// Answers the index buffer the device holds (0 for none), which the indexed draw checks.
fn draw_checks(e: &mut Engine, this: Ptr, what: &str, kind: u32) -> u32 {
    // Read in place: a copy of the bindings (their stream and constant maps) per draw cost more
    // than the rest of the draw (a29).
    let scene = in_scene(e, this);
    let b = bindings(e, this);
    let open = if !scene {
        Some("outside a scene")
    } else if !(D3DPT_POINTLIST..=D3DPT_TRIANGLEFAN).contains(&kind) {
        Some("an unknown primitive type")
    } else if b.declaration == 0 && b.fvf == 0 {
        Some("without a vertex declaration or FVF")
    } else if !b.streams.contains_key(&0) {
        Some("without stream 0")
    } else {
        None
    };
    if let Some(open) = open {
        panic!("IDirect3DDevice9::{what} {open} is not provided");
    }
    b.indices
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::DrawPrimitive (vtable +0x144)
/// `DrawPrimitive(type, start vertex, primitive count)`: answers `D3D_OK` after
/// [`draw_checks`]; nothing is drawn yet.
pub(super) fn draw_primitive(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    _start: u32,
    _count: u32,
) -> u32 {
    draw_checks(e, this, "DrawPrimitive", kind);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::DrawIndexedPrimitive (vtable +0x148)
/// `DrawIndexedPrimitive(type, base vertex, min index, vertex count, start index, primitive
/// count)`: answers `D3D_OK` after [`draw_checks`] and with an index buffer set (without one,
/// or for a point list, which indexed draws do not take, the run stops as not provided);
/// nothing is drawn yet.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_indexed_primitive(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    _base_vertex: u32,
    _min_index: u32,
    _vertices: u32,
    _start_index: u32,
    _count: u32,
) -> u32 {
    if draw_checks(e, this, "DrawIndexedPrimitive", kind) == 0 {
        panic!("IDirect3DDevice9::DrawIndexedPrimitive without an index buffer is not provided");
    }
    if kind == D3DPT_POINTLIST {
        panic!("IDirect3DDevice9::DrawIndexedPrimitive of a point list is not provided");
    }
    D3D_OK
}

/// Leaves stream 0 as a draw from memory leaves it: `buffer` (0 for none, released if it was
/// another), `offset` and `stride` (kept for `GetStreamSource` with no buffer too).
fn leave_stream_zero(e: &mut Engine, this: Ptr, buffer: u32, offset: u32, stride: u32) {
    mark(e, super::d3d9draw::Key::Stream(0));
    let old = if buffer != 0 {
        bindings(e, this)
            .streams
            .insert(0, (buffer, offset, stride))
    } else {
        bindings(e, this).streams.remove(&0)
    };
    if buffer == 0 {
        bindings(e, this).empty_strides.insert(0, stride);
    }
    hold(e, old.map_or(0, |o| o.0), buffer);
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::DrawPrimitiveUP (vtable +0x14C)
/// `DrawPrimitiveUP(type, primitive count, vertices, stride)`: a draw from the caller's memory.
/// Nothing is drawn yet (the viewer draws); what the call answers and leaves on stream 0 is the
/// retail runtime's, measured on this machine (2026-10-27, `scripts/d3d9-capture device`, a
/// windowed HAL device with an FVF set):
/// - in a scene with a nonzero stride it answers `D3D_OK` whatever the type (0, 7 and 9
///   included), the count (0 included) and the vertex pointer (null included): the runtime
///   checks none of them; stream 0 is then empty with offset and stride 0 (a vertex buffer it
///   held is released);
/// - in a scene with stride 0 it answers `D3DERR_INVALIDCALL`, stream 0 keeping its buffer with
///   offset and stride 0;
/// - outside a scene it answers `D3DERR_INVALIDCALL` until a draw from memory has succeeded in a
///   scene on the device (on a fresh device, after an empty scene, after a `Present`), stream 0
///   then empty with offset 0 and the given stride; after one it answers `D3D_OK` outside a scene
///   too, as in one.
///
/// Not provided (stop the run): without an FVF or a vertex declaration (the runtime faulted
/// there, measured with the declaration set to null), and stride 0 outside a scene (not
/// measured).
pub(super) fn draw_primitive_up(
    e: &mut Engine,
    this: Ptr,
    _kind: u32,
    _count: u32,
    _vertices: u32,
    stride: u32,
) -> u32 {
    let b = bindings(e, this);
    if b.declaration == 0 && b.fvf == 0 {
        panic!(
            "IDirect3DDevice9::DrawPrimitiveUP without a vertex declaration or FVF is not provided"
        );
    }
    let held = b.streams.get(&0).map_or(0, |s| s.0);
    let drawn_from_memory = b.drawn_from_memory;
    if in_scene(e, this) {
        if stride == 0 {
            leave_stream_zero(e, this, held, 0, 0);
            return D3DERR_INVALIDCALL;
        }
        mark(e, super::d3d9draw::Key::DrawnFromMemory);
        bindings(e, this).drawn_from_memory = true;
        leave_stream_zero(e, this, 0, 0, 0);
        return D3D_OK;
    }
    if stride == 0 {
        panic!("IDirect3DDevice9::DrawPrimitiveUP with stride 0 outside a scene is not provided");
    }
    if drawn_from_memory {
        leave_stream_zero(e, this, 0, 0, 0);
        D3D_OK
    } else {
        leave_stream_zero(e, this, 0, 0, stride);
        D3DERR_INVALIDCALL
    }
}

forwarded! {
    fn model_set_indices = set_indices(buffer: u32) => set_indices;
    fn model_set_vertex_declaration = set_vertex_declaration(declaration: u32)
        => set_vertex_declaration;
    fn model_set_fvf = set_fvf(fvf: u32) => set_fvf;
}

/// `SetIndices` forwarded ([`forwarded`]), or taken by a native section on this thread
/// (`super::d3d9device`'s `native`).
pub(super) fn fwd_set_indices(e: &mut Engine, this: Ptr, buffer: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) =
            super::d3d9device::native::bind(e, this, buffer, native_held(Held::Indices))
        {
            return model;
        }
    }
    model_set_indices(e, this, buffer)
}

/// `SetVertexDeclaration`, as [`fwd_set_indices`].
pub(super) fn fwd_set_vertex_declaration(e: &mut Engine, this: Ptr, declaration: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) =
            super::d3d9device::native::bind(e, this, declaration, native_held(Held::Declaration))
        {
            return model;
        }
    }
    model_set_vertex_declaration(e, this, declaration)
}

/// `SetFVF`, as [`fwd_set_indices`].
pub(super) fn fwd_set_fvf(e: &mut Engine, this: Ptr, fvf: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = super::d3d9device::native::fvf(e, this, fvf) {
            return model;
        }
    }
    model_set_fvf(e, this, fvf)
}

/// A binding's kind for a native section: its object code and which word.
fn native_held(which: Held) -> super::d3d9device::native::Bound {
    use super::d3d9device::native::Bound;
    match which {
        Held::Indices => Bound::Indices,
        Held::Declaration => Bound::Declaration,
        Held::VertexShader => Bound::VertexShader,
        Held::PixelShader => Bound::PixelShader,
    }
}

/// `SetStreamSource`, then (`NV_D3D9=real`) the real one; in one pass when it can
/// ([`stream_source_one_pass`]).
pub(super) fn fwd_set_stream_source(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) =
            super::d3d9device::native::stream_source(e, this, stream, buffer, offset, stride)
        {
            return model;
        }
    }
    if let Some(model) = stream_source_one_pass(e, this, stream, buffer, offset, stride) {
        return model;
    }
    let model = set_stream_source(e, this, stream, buffer, offset, stride);
    if model == D3D_OK {
        super::d3d9real::set_stream_source(e, this.addr(), stream, buffer, offset, stride, model);
    }
    model
}

/// `DrawPrimitive`, then (`NV_D3D9=real`) the real one; in one pass when it can
/// ([`draw_one_pass`]).
pub(super) fn fwd_draw_primitive(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    start: u32,
    count: u32,
) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = super::d3d9device::native::draw(e, this, kind, start, count) {
            return model;
        }
    } else {
        super::d3d9device::native::outside_draw(e, false);
    }
    let cmd = d3d9_stream::Cmd::DrawPrimitive {
        device: this.addr(),
        kind,
        start,
        count,
    };
    if let Some(model) = draw_one_pass(e, this, kind, false, cmd) {
        return model;
    }
    let model = draw_primitive(e, this, kind, start, count);
    if model == D3D_OK {
        super::d3d9real::draw_primitive(e, this.addr(), kind, start, count, model);
    }
    model
}

/// `DrawIndexedPrimitive`, then (`NV_D3D9=real`) the real one; in one pass when it can
/// ([`draw_one_pass`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn fwd_draw_indexed_primitive(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    base_vertex: u32,
    min_index: u32,
    vertices: u32,
    start_index: u32,
    count: u32,
) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = super::d3d9device::native::draw_indexed(
            e,
            this,
            kind,
            [base_vertex, min_index, vertices, start_index, count],
        ) {
            return model;
        }
    } else {
        super::d3d9device::native::outside_draw(e, false);
    }
    // As `super::d3d9real::draw_indexed_primitive`'s command.
    let cmd = d3d9_stream::Cmd::DrawIndexedPrimitive {
        device: this.addr(),
        kind,
        base_vertex: base_vertex as i32,
        min_index,
        vertices,
        start_index,
        count,
    };
    if let Some(model) = draw_one_pass(e, this, kind, true, cmd) {
        return model;
    }
    let model = draw_indexed_primitive(
        e,
        this,
        kind,
        base_vertex,
        min_index,
        vertices,
        start_index,
        count,
    );
    if model == D3D_OK {
        super::d3d9real::draw_indexed_primitive(
            e,
            this.addr(),
            kind,
            base_vertex,
            min_index,
            vertices,
            start_index,
            count,
            model,
        );
    }
    model
}

/// A forwarded `SetStreamSource` ([`set_stream_source`], then `super::d3d9real::set_stream_source`)
/// in one pass over the device's state: the bindings found once, the stream replaced and the
/// buffers' counts kept there, and the command sent with no second look-up of the devices or the
/// backend's state. The same model state, answer and commands as the two steps: when the buffer
/// let go of ends (neither the program nor a device holds it any more), its end comes first and
/// the command after it, as in the two steps. `None` (nothing done) when `NV_D3D9_ONE_PASS=0`.
#[inline]
fn stream_source_one_pass(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> Option<u32> {
    let held = crate::device_held(e);
    let crate::d3d9::DeviceState {
        device_objects,
        real,
        ..
    } = crate::device_mut(&mut e.device, held);
    if !one_pass_in(&mut device_objects.resources) {
        return None;
    }
    if stream >= STREAMS {
        return Some(D3DERR_INVALIDCALL);
    }
    if super::d3d9draw::any_cut() {
        super::d3d9draw::main_set(
            &mut device_objects.draw,
            super::d3d9draw::Key::Stream(stream),
        );
    }
    let drawing = super::d3d9draw::drawing_side(&device_objects.draw);
    let Resources {
        objects,
        bindings,
        draw_bindings,
        ..
    } = &mut device_objects.resources;
    let b = bindings_in(if drawing { draw_bindings } else { bindings }, this.addr());
    let device = this.addr();
    let cmd = d3d9_stream::Cmd::SetStreamSource {
        device,
        stream,
        buffer,
        offset,
        stride,
    };
    // The buffer the stream holds already: only the offset and stride change (as
    // [`set_stream_source`]).
    if buffer != 0 {
        if let Some(held) = b.streams.get_mut(&stream).filter(|s| s.0 == buffer) {
            *held = (buffer, offset, stride);
            if !b.empty_strides.is_empty() {
                b.empty_strides.remove(&stream);
            }
            super::d3d9real::record_in(real, device, cmd);
            return Some(D3D_OK);
        }
    }
    let Ok(new) = checked(objects, buffer, VERTEX_BUFFER_CODE) else {
        return Some(D3DERR_INVALIDCALL);
    };
    if !b.empty_strides.is_empty() {
        b.empty_strides.remove(&stream);
    }
    let old = if buffer != 0 {
        b.streams.insert(stream, (buffer, offset, stride))
    } else {
        b.streams.remove(&stream)
    }
    .map_or(0, |o| o.0);
    if old != buffer {
        if let Some(o) = new {
            o.bound += 1;
        }
        if old != 0 {
            // As [`unbind`]: the buffer ends once neither the program nor a device holds it.
            let o = objects
                .get_mut(&old)
                .expect("a Direct3D 9 buffer, shader or declaration of this layer");
            o.bound -= 1;
            if o.bound == 0 && o.references == 0 {
                destroy(e, Ptr::new(old));
                super::d3d9real::set_stream_source(
                    e, device, stream, buffer, offset, stride, D3D_OK,
                );
                return Some(D3D_OK);
            }
        }
    }
    super::d3d9real::record_in(real, device, cmd);
    Some(D3D_OK)
}

/// A forwarded draw (`DrawPrimitive`, or `DrawIndexedPrimitive` when `indexed`: [`draw_checks`],
/// then `super::d3d9real`'s command `cmd`) in one pass: the scene and the bindings read once and
/// the command sent with no second look-up of the devices or the backend's state. `None` (nothing
/// done) when `NV_D3D9_ONE_PASS=0` or for a draw the model does not provide (the two steps then
/// stop the run as before).
#[inline]
fn draw_one_pass(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    indexed: bool,
    cmd: d3d9_stream::Cmd<d3d9_stream::Data<'_>>,
) -> Option<u32> {
    let held = crate::device_held(e);
    let crate::d3d9::DeviceState {
        device_objects,
        real,
        ..
    } = crate::device_mut(&mut e.device, held);
    if !one_pass_in(&mut device_objects.resources) {
        return None;
    }
    let scene = super::d3d9device::in_scene_in(device_objects, this);
    let b = bindings_in(
        side_list(&device_objects.draw, &mut device_objects.resources),
        this.addr(),
    );
    let provided = scene
        && (D3DPT_POINTLIST..=D3DPT_TRIANGLEFAN).contains(&kind)
        && (b.declaration != 0 || b.fvf != 0)
        && b.streams.contains_key(&0)
        && (!indexed || (b.indices != 0 && kind != D3DPT_POINTLIST));
    if !provided {
        return None;
    }
    super::d3d9real::record_in(real, this.addr(), cmd);
    Some(D3D_OK)
}

/// `SetVertexShader` / `SetPixelShader`, then (`NV_D3D9=real`) the real shader.
pub(super) fn fwd_set_vertex_shader(e: &mut Engine, this: Ptr, shader: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) =
            super::d3d9device::native::bind(e, this, shader, native_held(Held::VertexShader))
        {
            return model;
        }
    }
    let model = set_vertex_shader(e, this, shader);
    if model == D3D_OK {
        super::d3d9real::set_shader(e, this.addr(), shader, false, model);
    }
    model
}

pub(super) fn fwd_set_pixel_shader(e: &mut Engine, this: Ptr, shader: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) =
            super::d3d9device::native::bind(e, this, shader, native_held(Held::PixelShader))
        {
            return model;
        }
    }
    let model = set_pixel_shader(e, this, shader);
    if model == D3D_OK {
        super::d3d9real::set_shader(e, this.addr(), shader, true, model);
    }
    model
}

macro_rules! forwarded_constants {
    ($($name:ident = $set:ident, $kind:expr;)*) => {$(
        pub(super) fn $name(e: &mut Engine, this: Ptr, start: u32, data: Ptr, count: u32) -> u32 {
            if engine_core::native_draw::in_section() {
                if let Some(model) =
                    super::d3d9device::native::constants(e, this, $kind, start, data, count)
                {
                    return model;
                }
            }
            if let Some(model) = set_constants_one_pass(e, this, $kind, start, data, count) {
                return model;
            }
            let model = $set(e, this, start, data, count);
            // Registers set again to the words they hold are not passed on: in a crowded street
            // about half the frame's 6,500 constant sets (measured 2026-11-20).
            let repeat = std::mem::take(&mut resources(e).constants_repeat)
                && super::d3d9device::skip_repeats(e);
            if model == D3D_OK && !repeat {
                super::d3d9real::set_constants(e, this.addr(), $kind, start, data.addr(), count, model);
            }
            model
        }
    )*};
}
forwarded_constants! {
    fwd_set_vertex_constant_f = set_vertex_constant_f, 0;
    fwd_set_vertex_constant_i = set_vertex_constant_i, 1;
    fwd_set_vertex_constant_b = set_vertex_constant_b, 2;
    fwd_set_pixel_constant_f = set_pixel_constant_f, 3;
    fwd_set_pixel_constant_i = set_pixel_constant_i, 4;
    fwd_set_pixel_constant_b = set_pixel_constant_b, 5;
}

/// The vertices a draw of `count` primitives of type `kind` takes (`D3DPT_POINTLIST` ..
/// `D3DPT_TRIANGLEFAN`).
pub(super) fn vertices_of(kind: u32, count: u32) -> u32 {
    match kind {
        1 => count,
        2 => 2 * count,
        3 => count + 1,
        4 => 3 * count,
        _ => count + 2,
    }
}

/// `DrawPrimitiveUP` ([`draw_primitive_up`]), then (`NV_D3D9=real`) the same draw on the real
/// device with the vertices from engine memory, when the model answers `D3D_OK` for a known
/// primitive type and a vertex pointer.
pub(super) fn fwd_draw_primitive_up(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    count: u32,
    vertices: u32,
    stride: u32,
) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) =
            super::d3d9device::native::draw_up(e, this, kind, count, vertices, stride)
        {
            return model;
        }
    } else {
        super::d3d9device::native::outside_draw(e, true);
    }
    let model = draw_primitive_up(e, this, kind, count, vertices, stride);
    if model == D3D_OK && vertices != 0 && (D3DPT_POINTLIST..=D3DPT_TRIANGLEFAN).contains(&kind) {
        super::d3d9real::draw_primitive_up(
            e,
            this.addr(),
            kind,
            count,
            vertices,
            stride,
            vertices_of(kind, count),
            model,
        );
    }
    model
}

// ---------------------------------------------------------------------------------------------
// Two producers (`super::d3d9draw`): the drawing side's locks, and its copy of the bindings.
// ---------------------------------------------------------------------------------------------

/// `Lock` from the drawing side of an open cut: a block of its own (freed at the join) holding
/// the buffer's bytes of the range as they are now, so main's locks of the same buffer (the
/// renderer's staging block, the dynamic buffers) never meet it; its unlock's upload goes into
/// the slot. The buffer's own bytes are not changed: the drawing side's writes reach the backend.
fn lock_drawing(e: &mut Engine, this: Ptr, offset: u32, size: u32, out: Ptr, flags: u32) -> u32 {
    let (length, bits) = match &object(e, this).kind {
        Kind::Buffer { desc, bits, .. } => (desc[4], *bits),
        _ => unreachable!("Lock is a buffer's slot"),
    };
    if out.is_null() || u64::from(offset) + u64::from(size) > u64::from(length) {
        return D3DERR_INVALIDCALL;
    }
    let size = if size == 0 { length - offset } else { size };
    // Main's bytes locked after the cut come after the drawing side's in the serial order, so this
    // lock must not start from them; piece 4 keeps the two sides' lock memory apart, so it does not
    // happen (`super::d3d9draw`'s notes). Caught here in debug builds.
    debug_assert!(
        flags & (D3DLOCK_DISCARD | D3DLOCK_NOOVERWRITE) != 0
            || !device!(e)
            .device_objects
            .draw
            .main_locked
            .get(&this.addr())
            .is_some_and(|m| m
                .iter()
                .any(|&(at, n)| at < offset + size && offset < at + n)),
        "NV_DRAW_THREAD: the drawing side locked bytes of buffer {:#x} that main locked after the cut",
        this.addr()
    );
    let block = e.mem.alloc(size.max(1));
    let now = if bits != 0 {
        e.mem.bytes(bits + offset, size)
    } else {
        match &object(e, this).kind {
            Kind::Buffer {
                kept: Some(kept), ..
            } => {
                let from = (offset as usize).min(kept.len());
                let to = (offset as usize + size as usize).min(kept.len());
                kept[from..to].to_vec()
            }
            _ => Vec::new(),
        }
    };
    if !now.is_empty() {
        e.mem.write(block, &now);
    }
    let draw = &mut device!(e).device_objects.draw;
    // What the drawing side wrote before in this cut, over the buffer's bytes: the serial order's.
    for (at, bytes) in draw.written.get(&this.addr()).into_iter().flatten() {
        let from = (*at).max(offset);
        let to = (*at + bytes.len() as u32).min(offset + size);
        if from < to {
            let part = &bytes[(from - at) as usize..(to - at) as usize];
            e.mem.write(block + (from - offset), part);
        }
    }
    draw.locks
        .entry(this.addr())
        .or_default()
        .push((block, offset, size));
    draw.blocks.push(block);
    e.mem.set_u32(out.addr(), block);
    super::d3d9real::buffer_locked(e, this.addr(), offset, size, flags, D3D_OK);
    let _ = flags;
    D3D_OK
}

/// `Unlock` from the drawing side ([`lock_drawing`]): the range's upload from its block.
fn unlock_drawing(e: &mut Engine, this: Ptr) -> u32 {
    let draw = &mut device!(e).device_objects.draw;
    let Some((block, offset, size)) = draw.locks.get_mut(&this.addr()).and_then(Vec::pop) else {
        return D3DERR_INVALIDCALL;
    };
    // Every byte of the block counts as written (a lock hands out the bytes the buffer has, so the
    // ones the game left are the same).
    let bytes = e.mem.bytes(block, size);
    device!(e)
        .device_objects
        .draw
        .written
        .entry(this.addr())
        .or_default()
        .push((offset, bytes));
    // The upload reads `memory + offset`: the block itself.
    super::d3d9real::buffer_unlocked(
        e,
        this.addr(),
        block.wrapping_sub(offset),
        offset + size,
        D3D_OK,
    );
    let _ = (block, offset, size);
    D3D_OK
}

/// Main locked `offset..offset + size` (0: to the end) of `this` while a cut may be open: noted
/// for the join ([`merge_buffer_bytes`]), nothing without one.
#[cold]
fn note_main_lock(e: &mut Engine, this: Ptr, offset: u32, size: u32) {
    let size = if size == 0 {
        match &object(e, this).kind {
            Kind::Buffer { desc, .. } => desc[4] - offset,
            _ => unreachable!("Lock is a buffer's slot"),
        }
    } else {
        size
    };
    let draw = &mut device!(e).device_objects.draw;
    if draw.device.is_some() {
        draw.main_locked
            .entry(this.addr())
            .or_default()
            .push((offset, size));
    }
}

/// The join: the drawing side's writes into buffers ([`DrawSide::written`], in unlock order) put
/// into the buffers' bytes, the serial order's, except where main locked the buffer after the
/// cut (`main_locked`: main's bytes come later). A buffer gone since is skipped; one main has
/// locked now gets them in its staging block too, which its last unlock keeps.
///
/// [`DrawSide::written`]: super::d3d9draw::DrawSide
pub(super) fn merge_buffer_bytes(
    e: &mut Engine,
    written: engine_core::AddrMap<u32, Vec<(u32, Vec<u8>)>>,
    main_locked: &engine_core::AddrMap<u32, Vec<(u32, u32)>>,
) {
    for (buffer, ranges) in written {
        let mains = main_locked.get(&buffer).map_or(&[][..], Vec::as_slice);
        put_drawing_bytes(e, buffer, ranges, mains);
    }
}

/// Main's lock of a buffer during a cut. When the drawing side has locked or written it in this
/// cut, main's lock comes after those writes in the serial order, so it waits for the drawing job
/// (`engine_core::real_threads::wait_draw`, the device lock given back meanwhile, as a sync call
/// waits) and the drawing side's bytes become the buffer's first ([`put_drawing_bytes`], except
/// where main locked it after the cut before). Counted, with a note the first time in a run:
/// piece 4 gives each side its own lock memory, so this should stay rare.
#[cold]
fn main_lock_during_cut(e: &mut Engine, this: Ptr) {
    let draw = &device!(e).device_objects.draw;
    if draw.device.is_none()
        || !(draw.written.contains_key(&this.addr())
            || draw.locks.get(&this.addr()).is_some_and(|l| !l.is_empty()))
    {
        return;
    }
    let waits = MAIN_LOCK_WAITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if waits == 0 {
        eprintln!(
            "NV_DRAW_THREAD: main locked a buffer the drawing side uses in the same frame: main \
             waits for the drawing job (counted from here)"
        );
    }
    engine_core::real_threads::wait_draw(e);
    let draw = &mut device!(e).device_objects.draw;
    let ranges = draw.written.remove(&this.addr()).unwrap_or_default();
    let mains = draw
        .main_locked
        .get(&this.addr())
        .cloned()
        .unwrap_or_default();
    put_drawing_bytes(e, this.addr(), ranges, &mains);
}

/// The times main's lock waited for the drawing job ([`main_lock_during_cut`]).
static MAIN_LOCK_WAITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Tests: [`MAIN_LOCK_WAITS`].
#[cfg(test)]
pub(super) fn main_lock_waits() -> u64 {
    MAIN_LOCK_WAITS.load(std::sync::atomic::Ordering::Relaxed)
}

/// The drawing side's writes into `buffer` (`ranges`, in unlock order) put into its bytes, except
/// where main locked it after the cut (`mains`). Nothing for a buffer gone since.
fn put_drawing_bytes(
    e: &mut Engine,
    buffer: u32,
    ranges: Vec<(u32, Vec<u8>)>,
    mains: &[(u32, u32)],
) {
    {
        let Some(o) = resources(e).objects.get(&buffer) else {
            return;
        };
        let Kind::Buffer {
            desc,
            bits,
            staging,
            ..
        } = &o.kind
        else {
            return;
        };
        let (bits, staging, length) = (*bits, *staging, desc[4]);
        for (at, bytes) in ranges {
            // The runs of this range main did not lock after the cut.
            let mut keep = vec![true; bytes.len()];
            for &(m, size) in mains {
                let from = m.max(at);
                let to = (m + size).min(at + bytes.len() as u32);
                if from < to {
                    keep[(from - at) as usize..(to - at) as usize].fill(false);
                }
            }
            let mut i = 0;
            while i < bytes.len() {
                if !keep[i] {
                    i += 1;
                    continue;
                }
                let start = i;
                while i < bytes.len() && keep[i] {
                    i += 1;
                }
                let run = &bytes[start..i];
                let place = at + start as u32;
                if bits != 0 {
                    e.mem.write(bits + place, run);
                    continue;
                }
                if staging != 0 {
                    e.mem.write(staging + place, run);
                }
                let o = resources(e)
                    .objects
                    .get_mut(&buffer)
                    .expect("looked up above");
                if let Kind::Buffer {
                    kept: Some(kept), ..
                } = &mut o.kind
                {
                    if kept.len() < length as usize {
                        kept.resize(length as usize, 0);
                    }
                    kept[place as usize..place as usize + run.len()].copy_from_slice(run);
                }
            }
        }
    }
}

/// The objects a bindings copy holds (streams' buffers, indices, declaration, shaders).
fn held_by(b: &Bindings) -> Vec<u32> {
    b.streams
        .values()
        .map(|s| s.0)
        .chain([b.indices, b.declaration, b.vertex_shader, b.pixel_shader])
        .filter(|&o| o != 0)
        .collect()
}

/// The cut: main's bindings of `device` copied for the drawing side, what they hold held once
/// more by the copy (the device's count of bindings, which the program never sees).
pub(super) fn copy_for_drawing(e: &mut Engine, device: u32) {
    let copy = bindings_in(&mut resources(e).bindings, device).clone();
    for o in held_by(&copy) {
        object(e, Ptr::new(o)).bound += 1;
    }
    let r = resources(e);
    r.draw_bindings.retain(|(d, _)| *d != device);
    r.draw_bindings.push((device, copy));
}

/// The join: main's bindings of `device` become the serial order's, main's value for each
/// binding in `set` (and each constant register `constants` marks) set by main after the cut,
/// the drawing side's copy's for every other; the copy's holds are let go of, and main's for what
/// the copy's values replace.
pub(super) fn merge_drawing(
    e: &mut Engine,
    device: u32,
    set: &std::collections::HashSet<super::d3d9draw::Key>,
    constants: &[u64],
) {
    use super::d3d9draw::Key;
    let r = resources(e);
    let Some(at) = r.draw_bindings.iter().position(|(d, _)| *d == device) else {
        return;
    };
    let (_, draw) = r.draw_bindings.swap_remove(at);
    let take = |k: Key| !set.contains(&k);
    let mut unbound = Vec::new();
    {
        let main = bindings_in(&mut resources(e).bindings, device);
        let streams: std::collections::BTreeSet<u32> = main
            .streams
            .keys()
            .chain(draw.streams.keys())
            .chain(main.empty_strides.keys())
            .chain(draw.empty_strides.keys())
            .copied()
            .collect();
        for s in streams {
            let (old, copy) = (main.streams.get(&s).copied(), draw.streams.get(&s).copied());
            if take(Key::Stream(s)) {
                match copy {
                    Some(v) => main.streams.insert(s, v),
                    None => main.streams.remove(&s),
                };
                match draw.empty_strides.get(&s) {
                    Some(&v) => main.empty_strides.insert(s, v),
                    None => main.empty_strides.remove(&s),
                };
                unbound.extend(old.map(|o| o.0));
            } else {
                unbound.extend(copy.map(|c| c.0));
            }
        }
        for (key, word, copy) in [
            (Key::Indices, &mut main.indices, draw.indices),
            (Key::Declaration, &mut main.declaration, draw.declaration),
            (
                Key::VertexShader,
                &mut main.vertex_shader,
                draw.vertex_shader,
            ),
            (Key::PixelShader, &mut main.pixel_shader, draw.pixel_shader),
        ] {
            if take(key) {
                unbound.push(std::mem::replace(word, copy));
            } else {
                unbound.push(copy);
            }
        }
        if take(Key::Fvf) {
            main.fvf = draw.fvf;
            main.fvf_last = draw.fvf_last;
        }
        if take(Key::DrawnFromMemory) {
            main.drawn_from_memory = draw.drawn_from_memory;
        }
        if !draw.constants.is_empty() {
            if main.constants.is_empty() {
                main.constants = vec![[0; 4]; 6 * CONSTANT_SLOTS];
                main.constants_set = vec![0; 6 * CONSTANT_SLOTS / 64];
            }
            for slot in 0..6 * CONSTANT_SLOTS {
                let main_set = constants
                    .get(slot / 64)
                    .is_some_and(|w| w & (1 << (slot % 64)) != 0);
                if !main_set {
                    main.constants[slot] = draw.constants[slot];
                    let bit = 1u64 << (slot % 64);
                    let word = &mut main.constants_set[slot / 64];
                    *word = (*word & !bit) | (draw.constants_set[slot / 64] & bit);
                }
            }
        }
    }
    for o in unbound.into_iter().filter(|&o| o != 0) {
        unbind(e, Ptr::new(o));
    }
}

/// At the join: `object` (a buffer, shader or declaration a release or unbinding on the drawing
/// side would have ended) ends now if nothing holds it. False when it is no object of this module.
pub(super) fn end_if_unheld(e: &mut Engine, object: u32) -> bool {
    let Some(o) = resources(e).objects.get(&object) else {
        return false;
    };
    if o.references == 0 && o.bound == 0 {
        destroy(e, Ptr::new(object));
    }
    true
}

/// One device's bindings and this module's objects, for a bulk update of the model
/// (`super::d3d9device::bulk_update`): binding commands as the stream carries them, each checked
/// first ([`Bulk::check`]), then taken as the per-call path takes it ([`Bulk::take`]), with no
/// command sent.
pub(super) struct Bulk<'a> {
    objects: &'a mut engine_core::AddrMap<u32, Object>,
    /// Main's bindings (the bulk update is refused while a cut is open), the device's made at its
    /// first binding taken, as the per-call path makes them.
    list: &'a mut Vec<(u32, Bindings)>,
    device: u32,
}

/// [`Bulk`] for `device`.
pub(super) fn bulk_in(r: &mut Resources, device: u32) -> Bulk<'_> {
    Bulk {
        objects: &mut r.objects,
        list: &mut r.bindings,
        device,
    }
}

impl Bulk<'_> {
    /// Whether `cmd` is a binding the per-call path takes for the device as the command gives it:
    /// the declaration, FVF, a shader, a stream source (streams 0 to 15) or the indices, each object
    /// none or one of this module of the kind the call binds, or constant registers within their
    /// kind's with the bytes of that many registers. False for any other command.
    pub(super) fn check(&self, cmd: &d3d9_stream::Cmd<d3d9_stream::Data<'_>>) -> bool {
        use d3d9_stream::Cmd;
        let of = |object: u32, code: u32| {
            object == 0 || self.objects.get(&object).is_some_and(|o| o.code == code)
        };
        let (on, ok) = match *cmd {
            Cmd::SetVertexDeclaration {
                device,
                declaration,
            } => (device, of(declaration, DECLARATION_CODE)),
            Cmd::SetFvf { device, .. } => (device, true),
            Cmd::SetShader {
                device,
                pixel,
                shader,
            } => {
                let code = if pixel {
                    PIXEL_SHADER_CODE
                } else {
                    VERTEX_SHADER_CODE
                };
                (device, of(shader, code))
            }
            Cmd::SetStreamSource {
                device,
                stream,
                buffer,
                ..
            } => (device, stream < STREAMS && of(buffer, VERTEX_BUFFER_CODE)),
            Cmd::SetIndices { device, buffer } => (device, of(buffer, INDEX_BUFFER_CODE)),
            Cmd::SetConstants {
                device,
                kind,
                start,
                count,
                data,
            } => {
                let size = if kind % 3 == 2 { 4 } else { 16 };
                let ok = kind <= 5
                    && u64::from(start) + u64::from(count) <= u64::from(registers(kind))
                    && u64::from(data.len()) == size * u64::from(count);
                (device, ok)
            }
            _ => return false,
        };
        ok && on == self.device
    }

    /// Takes `cmd`, a binding [`Bulk::check`] passed, into the model as the per-call path does:
    /// the object bound counted, the one let go of released, a stream's empty stride forgotten, the
    /// registers stored and marked set. An object neither the program nor the device holds any
    /// more is put on `ending` (the caller ends it after the update, as [`end_if_unheld`]).
    pub(super) fn take(
        &mut self,
        cmd: d3d9_stream::Cmd<d3d9_stream::Data<'_>>,
        ending: &mut Vec<u32>,
    ) {
        use d3d9_stream::Cmd;
        let b = bindings_in(self.list, self.device);
        let objects = &mut *self.objects;
        // As [`hold`]: the new object counted, the old one released (the same one changes nothing).
        let mut hold = |old: u32, new: u32| {
            if old == new {
                return;
            }
            if new != 0 {
                objects.get_mut(&new).expect("a checked object").bound += 1;
            }
            if old != 0 {
                let o = objects.get_mut(&old).expect("a bound object lives");
                o.bound -= 1;
                if o.bound == 0 && o.references == 0 {
                    ending.push(old);
                }
            }
        };
        match cmd {
            Cmd::SetVertexDeclaration { declaration, .. } => {
                b.fvf_last = false;
                hold(
                    std::mem::replace(&mut b.declaration, declaration),
                    declaration,
                );
            }
            Cmd::SetFvf { fvf, .. } => {
                b.fvf = fvf;
                b.fvf_last = true;
            }
            Cmd::SetShader { pixel, shader, .. } => {
                let word = if pixel {
                    &mut b.pixel_shader
                } else {
                    &mut b.vertex_shader
                };
                hold(std::mem::replace(word, shader), shader);
            }
            Cmd::SetIndices { buffer, .. } => {
                hold(std::mem::replace(&mut b.indices, buffer), buffer);
            }
            Cmd::SetStreamSource {
                stream,
                buffer,
                offset,
                stride,
                ..
            } => {
                if !b.empty_strides.is_empty() {
                    b.empty_strides.remove(&stream);
                }
                let old = if buffer != 0 {
                    b.streams.insert(stream, (buffer, offset, stride))
                } else {
                    b.streams.remove(&stream)
                };
                hold(old.map_or(0, |o| o.0), buffer);
            }
            Cmd::SetConstants {
                kind,
                start,
                count,
                data,
                ..
            } => {
                if b.constants.is_empty() {
                    b.constants = vec![[0; 4]; 6 * CONSTANT_SLOTS];
                    b.constants_set = vec![0; 6 * CONSTANT_SLOTS / 64];
                }
                let bytes = data.bytes();
                let word = |i: usize| {
                    u32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().expect("4 bytes"))
                };
                let first = usize::from(kind) * CONSTANT_SLOTS + start as usize;
                for i in 0..count as usize {
                    b.constants[first + i] = if kind % 3 == 2 {
                        [word(i), 0, 0, 0]
                    } else {
                        [
                            word(4 * i),
                            word(4 * i + 1),
                            word(4 * i + 2),
                            word(4 * i + 3),
                        ]
                    };
                    let slot = first + i;
                    b.constants_set[slot / 64] |= 1 << (slot % 64);
                }
            }
            other => unreachable!("{} is no binding", other.name()),
        }
    }
}

/// Tests: `device`'s bindings in a fixed order (declaration, FVF, shaders, indices, the streams and
/// empty strides by stream, whether it drew from memory, every constant register's words and set
/// bits), and every object's address, references and bindings ([`held_for_tests`]); empty bindings
/// for a device with none made.
#[cfg(test)]
pub(super) fn model_for_tests(e: &mut Engine, device: u32) -> Vec<u32> {
    let mut out = held_for_tests(e);
    let r = resources(e);
    let Some((_, b)) = r.bindings.iter().find(|(d, _)| *d == device) else {
        return out;
    };
    out.extend([
        b.declaration,
        b.fvf,
        b.vertex_shader,
        b.pixel_shader,
        b.indices,
    ]);
    out.push(u32::from(b.drawn_from_memory));
    out.extend(b.constants.iter().flatten());
    out.extend(
        b.constants_set
            .iter()
            .flat_map(|w| [*w as u32, (*w >> 32) as u32]),
    );
    out
}
