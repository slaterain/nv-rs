//! `Ni2DBuffer` (Xbox PDB), the renderer's 2D surface: its constructor, destructors, `GetRTTI`,
//! `IsEqual`, `GetViewerStrings`, the renderer data pointer, `CreateRendererData`, the two creators
//! and the two copies through the renderer.
//!
//! **Native.** Every read, store and call stays the exe's, in its order. Typed calls: this module's
//! own members. Called by address: `NiObject`'s constructor, destructor, `IsEqual` and
//! `GetViewerStrings`, the allocation and sized delete, `NiPointer`'s assignment (`00a5f860`), the
//! viewer-string calls and the reference count imports. The virtual calls (the buffer's `GetRTTI`,
//! the data's `DeleteThis`, the renderer's slots 0x114, 0x118 and 0x154) stay virtual. No extender
//! wraps or patches a member.
//!
//! **Which thread.** The family's row, [`Threads::Both`](engine_core::typed::Threads::Both). No
//! floats.

use super::FAMILY;
use crate::image;
use engine_core::ptr::{Layout, Ptr};
use engine_core::{args, typed_call, Engine};

image! {
    /// `Ni2DBuffer` (Xbox PDB).
    pub struct Ni2DBuffer / Ni2DBufferImage: 0x14 {
        /// The vtable.
        0x00 vtable: u32,
        /// `m_uiRefCount` (Xbox PDB, `NiRefObject`).
        0x04 m_uiRefCount: u32,
        /// `m_uiWidth` (Xbox PDB).
        0x08 m_uiWidth: u32,
        /// `m_uiHeight` (Xbox PDB).
        0x0c m_uiHeight: u32,
        /// `m_spRendererData` (Xbox PDB).
        0x10 m_spRendererData: u32,
    }
}

const VTABLE: u32 = 0x0109_f4dc;
/// `Ni2DBuffer::ms_RTTI`; its first word is the class name.
const RTTI: u32 = 0x011f_5d00;
const DEPTH_STENCIL_BUFFER_RTTI: u32 = 0x011f_603c;
/// `NiRenderer::ms_pkRenderer`.
const RENDERER: u32 = 0x011f_4748;
const SLOT_DELETE_THIS: u32 = 4;
const SLOT_GET_RTTI: u32 = 8;
const SLOT_FAST_COPY: u32 = 0x114;
const SLOT_COPY: u32 = 0x118;
const SLOT_CREATE_DEPTH_STENCIL_DATA: u32 = 0x154;
const REF_COUNT: u32 = 4;
const RTTI_BASE: u32 = 4;
/// The renderer data's word that `00a8f2c0` requires set.
const DATA_SURFACE: u32 = 0xc;
const DELETE_FREES: u32 = 1;
/// The viewer-string array: its capacity, size and growth step (16-bit each).
const STRINGS_CAPACITY: u32 = 0x8;
const STRINGS_SIZE: u32 = 0xa;
const STRINGS_STEP: u32 = 0xe;

const NI_OBJECT_NEW: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const NEW_OBJECT: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const POINTER_ASSIGN: u32 = 0x00a5_f860;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn release(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(
            INTERLOCKED_DECREMENT,
            &args![object.wrapping_add(REF_COUNT)],
        )
        .u32()
            == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &[]);
    }
}

/// The destructor body both destructors run: the vtable, the data's reference given up,
/// `NiObject`'s destructor.
fn destruct(e: &mut Engine, this: Ptr<Ni2DBuffer>) {
    e.set(this, Ni2DBuffer::vtable, VTABLE);
    let data = e.get(this, Ni2DBuffer::m_spRendererData);
    release(e, data);
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
}

/// A new buffer (`00aa13e0`) built in place; 0 when the allocation fails.
fn allocate_built(e: &mut Engine) -> Ptr<Ni2DBuffer> {
    let buffer: Ptr<Ni2DBuffer> = e.call(NEW_OBJECT, &args![Ni2DBuffer::SIZE]).ptr();
    if !buffer.is_null() {
        e.call(NI_OBJECT_NEW, &args![buffer]);
        e.set(buffer, Ni2DBuffer::vtable, VTABLE);
        e.set(buffer, Ni2DBuffer::m_uiWidth, 0);
        e.set(buffer, Ni2DBuffer::m_uiHeight, 0);
        e.set(buffer, Ni2DBuffer::m_spRendererData, 0);
    }
    buffer
}

/// A copy through the renderer's `slot` (thiscall, `RET 0x10`): only when this buffer has data,
/// there is a renderer and the destination has data; the renderer's low byte answers.
fn copy_through_renderer(
    e: &mut Engine,
    slot: u32,
    this: Ptr<Ni2DBuffer>,
    destination: Ptr<Ni2DBuffer>,
    words: [u32; 3],
) -> bool {
    let has_data = e.get(this, Ni2DBuffer::m_spRendererData) != 0;
    let renderer = e.mem.u32(RENDERER);
    if !has_data || renderer == 0 || e.get(destination, Ni2DBuffer::m_spRendererData) == 0 {
        return false;
    }
    let [first, second, third] = words;
    e.vcall(
        renderer,
        slot,
        &args![this, destination, first, second, third],
    )
    .u8()
        != 0
}

// Typed from 00a88a50
/// `Ni2DBuffer::IsEqual` (Xbox PDB; thiscall, `RET 4`): `NiObject::IsEqual`'s byte as a boolean.
pub fn is_equal(e: &mut Engine, this: Ptr<Ni2DBuffer>, other: Ptr) -> bool {
    e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).u8() != 0
}

// Typed from 00a8f0a0
/// `Ni2DBuffer::FastCopy` (Xbox PDB): through the renderer's slot 0x114.
pub fn fast_copy(
    e: &mut Engine,
    this: Ptr<Ni2DBuffer>,
    destination: Ptr<Ni2DBuffer>,
    first: u32,
    second: u32,
    third: u32,
) -> bool {
    copy_through_renderer(e, SLOT_FAST_COPY, this, destination, [first, second, third])
}

// Typed from 00a8f0f0
/// `Ni2DBuffer::Copy` (Xbox PDB): through the renderer's slot 0x118.
pub fn copy(
    e: &mut Engine,
    this: Ptr<Ni2DBuffer>,
    destination: Ptr<Ni2DBuffer>,
    first: u32,
    second: u32,
    third: u32,
) -> bool {
    copy_through_renderer(e, SLOT_COPY, this, destination, [first, second, third])
}

// Typed from 00a8f140
/// The renderer data's `NiPointer` assignment (thiscall, `RET 4`).
pub fn set_renderer_data(e: &mut Engine, this: Ptr<Ni2DBuffer>, data: Ptr) {
    let old = e.get(this, Ni2DBuffer::m_spRendererData);
    if old == data.addr() {
        return;
    }
    release(e, old);
    e.set(this, Ni2DBuffer::m_spRendererData, data.addr());
    if !data.is_null() {
        e.call(
            INTERLOCKED_INCREMENT,
            &args![data.addr().wrapping_add(REF_COUNT)],
        );
    }
}

// Typed from 00a8f190
/// The constructor (thiscall): `NiObject`'s, then no sides, the vtable and no data; answers `this`.
pub fn construct(e: &mut Engine, this: Ptr<Ni2DBuffer>) -> Ptr<Ni2DBuffer> {
    e.call(NI_OBJECT_NEW, &args![this]);
    e.set(this, Ni2DBuffer::m_uiWidth, 0);
    e.set(this, Ni2DBuffer::m_uiHeight, 0);
    e.set(this, Ni2DBuffer::vtable, VTABLE);
    e.set(this, Ni2DBuffer::m_spRendererData, 0);
    this
}

// Typed from 00a8f1b0
/// `Ni2DBuffer::GetRTTI` (Xbox PDB).
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00a8f1c0
/// The destructor body (thiscall; `NiObject`'s by a tail jump).
pub fn destructor(e: &mut Engine, this: Ptr<Ni2DBuffer>) {
    destruct(e, this);
}

// Typed from 00a8f200
/// `Ni2DBuffer::CreateRendererData` (Xbox PDB; thiscall, `RET 8`): true with data already; else
/// only a depth/stencil buffer gets some, true without a renderer, else the renderer's slot
/// 0x154's byte.
pub fn create_renderer_data(
    e: &mut Engine,
    this: Ptr<Ni2DBuffer>,
    first: u32,
    second: u32,
) -> bool {
    if e.get(this, Ni2DBuffer::m_spRendererData) != 0 {
        return true;
    }
    let mut rtti = e.vcall(this.addr(), SLOT_GET_RTTI, &[]).u32();
    while rtti != DEPTH_STENCIL_BUFFER_RTTI {
        if rtti == 0 {
            return false;
        }
        rtti = e.mem.u32(rtti.wrapping_add(RTTI_BASE));
    }
    let renderer = e.mem.u32(RENDERER);
    if renderer == 0 {
        return true;
    }
    e.vcall(
        renderer,
        SLOT_CREATE_DEPTH_STENCIL_DATA,
        &args![this, first, second],
    )
    .u8()
        != 0
}

// Typed from 00a8f260
/// `cdecl(width, height)`: a new buffer with these sides (written through 0 when the allocation
/// fails, as the exe does).
pub fn create(e: &mut Engine, width: u32, height: u32) -> Ptr<Ni2DBuffer> {
    let buffer = allocate_built(e);
    e.set(buffer, Ni2DBuffer::m_uiWidth, width);
    e.set(buffer, Ni2DBuffer::m_uiHeight, height);
    buffer
}

// Typed from 00a8f2c0
/// `cdecl(width, height, data)`: null without data or with its word +0xc clear; else a new buffer
/// (through 0 when the allocation fails) with the sides and the data, by `00a5f860` and then by
/// [`set_renderer_data`].
pub fn create_with_data(e: &mut Engine, width: u32, height: u32, data: Ptr) -> Ptr<Ni2DBuffer> {
    if data.is_null() || e.mem.u32(data.addr().wrapping_add(DATA_SURFACE)) == 0 {
        return Ptr::new(0);
    }
    let buffer = allocate_built(e);
    e.set(buffer, Ni2DBuffer::m_uiHeight, height);
    e.set(buffer, Ni2DBuffer::m_uiWidth, width);
    let holder = buffer.addr().wrapping_add(Ni2DBuffer::m_spRendererData.off);
    e.call(POINTER_ASSIGN, &args![holder, data]);
    typed_call!(FAMILY, 0x00a8_f140, set_renderer_data(e, buffer, data));
    buffer
}

// Typed from 00a8f330
/// The scalar deleting destructor (thiscall, `RET 4`): the body, then the sized delete when bit 0
/// of `flags` is set; answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<Ni2DBuffer>,
    flags: u32,
) -> Ptr<Ni2DBuffer> {
    destruct(e, this);
    if flags & DELETE_FREES != 0 {
        e.call(SIZED_DELETE, &args![this, Ni2DBuffer::SIZE]);
    }
    this
}

// Typed from 00a8f380
/// `Ni2DBuffer::GetViewerStrings` (Xbox PDB; thiscall, `RET 4`): `NiObject`'s, then the class
/// name appended to the array, grown by its step first when full.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings = strings.addr();
    e.call(NI_OBJECT_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.wrapping_add(STRINGS_SIZE)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(STRINGS_CAPACITY))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(STRINGS_STEP)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(e, Ptr::new(strings), size, slot)
        );
    });
}
