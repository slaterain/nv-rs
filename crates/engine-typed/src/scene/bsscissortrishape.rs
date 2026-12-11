//! `BSMain/bsscissortrishape.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSScissorTriShape` is an `NiTriShape` (0xD4 bytes on PC) with a
//! rectangle (`kRect`, a Windows `RECT`: left, top, right, bottom). Its
//! `RenderImmediate` switches a render state on the renderer's device and
//! hands it the rectangle around the `NiTriShape` drawing when the
//! rectangle passes the test described there.
//!
//! The C++ exception-unwinding frame of `CreateClone` is not translated;
//! it carries the `Translation incomplete` marker.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// Address of the `BSScissorTriShape` vtable.
pub(crate) const BS_SCISSOR_TRI_SHAPE_VTABLE: u32 = 0x010c_2e7c;
/// Address of `BSScissorTriShape`'s run-time type information.
pub(crate) const BS_SCISSOR_TRI_SHAPE_RTTI: u32 = 0x0120_3348;
/// Size of a `BSScissorTriShape` on PC (the Xbox build is 0x100).
pub(crate) const BS_SCISSOR_TRI_SHAPE_SIZE: u32 = 0xd4;

/// The allocator `00aa13e0` (cdecl, size): returns the block.
const ALLOCATE: u32 = 0x00aa_13e0;
/// The sized free `00aa1460` (cdecl, block, size).
const FREE_SIZED: u32 = 0x00aa_1460;
/// The `NiTriShape` constructor without arguments that `00c5ceb0` calls
/// (`00a744a0`, thiscall).
const NI_TRI_SHAPE_CONSTRUCT_DEFAULT: u32 = 0x00a7_44a0;
/// `NiTriShape::NiTriShape` (Xbox PDB, `00a74410`): thiscall, nine words.
const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
/// The `NiTriShape` destructor body the `BSScissorTriShape` one ends with
/// (`00a89760`, thiscall, no arguments).
const NI_TRI_SHAPE_DESTRUCT: u32 = 0x00a8_9760;
/// The `NiTriShape` `CopyMembers(this, target, cloneProcess)` that
/// `00c5d0a0` ends with (`00a744c0`).
const NI_TRI_SHAPE_COPY_MEMBERS: u32 = 0x00a7_44c0;
/// `NiTriShape::GetViewerStrings(this, strings)` (Xbox PDB).
const NI_TRI_SHAPE_GET_VIEWER_STRINGS: u32 = 0x00a7_4690;
/// `NiTriShape::RenderImmediate(this, renderer)` (Xbox PDB).
const NI_TRI_SHAPE_RENDER_IMMEDIATE: u32 = 0x00a7_45c0;

/// Offset in the renderer of the device object `RenderImmediate` calls.
const RENDERER_DEVICE: u32 = 0x288;
/// The device's vtable slot called with a state number and a value. The
/// device is a COM interface (`this` is pushed); in the Direct3D 9 device
/// interface this slot is `SetRenderState` (not confirmed from the exe).
const DEVICE_SLOT_SET_STATE: u32 = 0xe4;
/// The device's vtable slot called with the address of the rectangle; in
/// the Direct3D 9 device interface it is `SetScissorRect` (not confirmed
/// from the exe).
const DEVICE_SLOT_SET_RECTANGLE: u32 = 0x12c;
/// The state number passed to [`DEVICE_SLOT_SET_STATE`] (in Direct3D 9,
/// `D3DRS_SCISSORTESTENABLE`; not confirmed from the exe).
const DEVICE_STATE_0XAE: u32 = 0xae;

crate::image! {
    /// `BSScissorTriShape` (Xbox PDB), 0xD4 bytes on PC; `kRect` sits 0x2C
    /// lower than in the Xbox PDB (+0xF0 there).
    pub struct BSScissorTriShape / BSScissorTriShapeImage: 0xd4 {
0x0 reserved_0: [u8; 196],
0xC4 kRect_left: i32,
0xC8 kRect_top: i32,
0xCC kRect_right: i32,
0xD0 kRect_bottom: i32,
}
}

type Shape = Ptr<BSScissorTriShape>;

// Typed from 00c5ceb0
/// The `BSScissorTriShape` constructor without arguments: builds the
/// `NiTriShape` (`00a744a0`) and sets the vtable; the rectangle is left as
/// it is. Returns `this`.
pub fn fn_00c5ceb0(e: &mut Engine, this: Shape) -> Shape {
    e.call(NI_TRI_SHAPE_CONSTRUCT_DEFAULT, &args![this]);
    e.mem.set_u32(this.addr(), BS_SCISSOR_TRI_SHAPE_VTABLE);
    this
}

// Typed from 00c5cf30
/// `BSScissorTriShape::BSScissorTriShape` (Xbox PDB): passes its first nine
/// words unchanged to `NiTriShape::NiTriShape` (the first, sixth and eighth
/// as 16-bit values), sets the vtable and stores the rectangle. Returns
/// `this`.
#[allow(clippy::too_many_arguments)]
pub fn bs_scissor_tri_shape_bs_scissor_tri_shape(
    e: &mut Engine,
    this: Shape,
    tri_shape_arg_1: u16,
    tri_shape_arg_2: u32,
    tri_shape_arg_3: u32,
    tri_shape_arg_4: u32,
    tri_shape_arg_5: u32,
    tri_shape_arg_6: u16,
    tri_shape_arg_7: u32,
    tri_shape_arg_8: u16,
    tri_shape_arg_9: u32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Shape {
    e.call(
        NI_TRI_SHAPE_CONSTRUCT,
        &args![
            this,
            tri_shape_arg_1,
            tri_shape_arg_2,
            tri_shape_arg_3,
            tri_shape_arg_4,
            tri_shape_arg_5,
            tri_shape_arg_6,
            tri_shape_arg_7,
            tri_shape_arg_8,
            tri_shape_arg_9
        ],
    );
    e.mem.set_u32(this.addr(), BS_SCISSOR_TRI_SHAPE_VTABLE);
    e.set(this, BSScissorTriShape::kRect_left, left);
    e.set(this, BSScissorTriShape::kRect_top, top);
    e.set(this, BSScissorTriShape::kRect_right, right);
    e.set(this, BSScissorTriShape::kRect_bottom, bottom);
    this
}

// Typed from 00c5cfb0
/// The `BSScissorTriShape` destructor body: restores the vtable and runs the
/// `NiTriShape` one (`00a89760`).
pub fn fn_00c5cfb0(e: &mut Engine, this: Shape) {
    e.mem.set_u32(this.addr(), BS_SCISSOR_TRI_SHAPE_VTABLE);
    e.call(NI_TRI_SHAPE_DESTRUCT, &args![this]);
}

// Typed from 00c5cfd0
/// Sets the rectangle (left, top, right, bottom). Ghidra's library match
/// names this body `CPane::SetBorders`; it is the four stores into `kRect`.
pub fn fn_00c5cfd0(e: &mut Engine, this: Shape, left: i32, top: i32, right: i32, bottom: i32) {
    e.set(this, BSScissorTriShape::kRect_left, left);
    e.set(this, BSScissorTriShape::kRect_top, top);
    e.set(this, BSScissorTriShape::kRect_right, right);
    e.set(this, BSScissorTriShape::kRect_bottom, bottom);
}

// Typed from 00c5d010
/// `BSScissorTriShape::CreateClone` (Xbox PDB): allocates 0xD4 bytes and
/// constructs a shape in them with `00c5ceb0` (null if the allocation
/// failed), then copies this shape's members into it (`00c5d0a0`, which
/// also runs on a null result, as in the game).
// Translation incomplete: 00c5d010 - C++ exception unwinding frame is not translated.
pub fn bs_scissor_tri_shape_create_clone(e: &mut Engine, this: Shape, clone_process: u32) -> Shape {
    let block = e.call(ALLOCATE, &args![BS_SCISSOR_TRI_SHAPE_SIZE]).u32();
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c5_ceb0, fn_00c5ceb0(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c5_d0a0,
        fn_00c5d0a0(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c5d0a0
/// The `CopyMembers` `CreateClone` calls: copies the rectangle into
/// `target`, then runs the `NiTriShape` one (`00a744c0`).
pub fn fn_00c5d0a0(e: &mut Engine, this: Shape, target: Shape, clone_process: u32) {
    for word in 0..4 {
        let value = e.mem.u32(this.addr() + 0xc4 + 4 * word);
        e.mem.set_u32(target.addr() + 0xc4 + 4 * word, value);
    }
    e.call(
        NI_TRI_SHAPE_COPY_MEMBERS,
        &args![this, target, clone_process],
    );
}

// Typed from 00c5d0f0
/// `BSScissorTriShape::GetViewerStrings` (Xbox PDB): forwards to
/// `NiTriShape::GetViewerStrings`.
pub fn bs_scissor_tri_shape_get_viewer_strings(e: &mut Engine, this: Shape, strings: Ptr) {
    e.call(NI_TRI_SHAPE_GET_VIEWER_STRINGS, &args![this, strings]);
}

/// The device object of the renderer (re-read before every use, as the
/// game does).
fn renderer_device(e: &Engine, renderer: Ptr) -> u32 {
    e.mem.u32(renderer.addr() + RENDERER_DEVICE)
}

// Typed from 00c5d110
/// `BSScissorTriShape::RenderImmediate` (Xbox PDB): draws the shape through
/// `NiTriShape::RenderImmediate`. Before it, when the rectangle is not all
/// zero and either both `left` and `right` are negative, both are above 1,
/// both `top` and `bottom` are negative, or both are above 1 (signed
/// comparisons), the renderer's device (`renderer + 0x288`) gets state
/// 0xAE set to 1 (slot 0xE4) and the rectangle's address (slot 0x12C); after
/// the drawing, state 0xAE goes back to 0.
pub fn bs_scissor_tri_shape_render_immediate(e: &mut Engine, this: Shape, renderer: Ptr) {
    let left = e.get(this, BSScissorTriShape::kRect_left);
    let top = e.get(this, BSScissorTriShape::kRect_top);
    let right = e.get(this, BSScissorTriShape::kRect_right);
    let bottom = e.get(this, BSScissorTriShape::kRect_bottom);
    let any_set = bottom != 0 || top != 0 || left != 0 || right != 0;
    let enable = any_set
        && ((left < 0 && right < 0)
            || (left > 1 && right > 1)
            || (top < 0 && bottom < 0)
            || (top > 1 && bottom > 1));
    if enable {
        let device = renderer_device(e, renderer);
        e.vcall(
            device,
            DEVICE_SLOT_SET_STATE,
            &args![DEVICE_STATE_0XAE, 1u32],
        );
        let device = renderer_device(e, renderer);
        e.vcall(
            device,
            DEVICE_SLOT_SET_RECTANGLE,
            &args![this.addr() + 0xc4],
        );
    }
    e.call(NI_TRI_SHAPE_RENDER_IMMEDIATE, &args![this, renderer]);
    if enable {
        let device = renderer_device(e, renderer);
        e.vcall(
            device,
            DEVICE_SLOT_SET_STATE,
            &args![DEVICE_STATE_0XAE, 0u32],
        );
    }
}

// Typed from 00c5d260
/// `BSScissorTriShape::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor body and, when bit 0 of `flags` is set, frees the 0xD4 bytes.
/// Returns `this`.
pub fn bs_scissor_tri_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Shape,
    flags: u32,
) -> Shape {
    typed_call!(FAMILY, 0x00c5_cfb0, fn_00c5cfb0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_SIZED, &args![this, BS_SCISSOR_TRI_SHAPE_SIZE]);
    }
    this
}

// Typed from 00c5d2a0
/// `BSScissorTriShape::GetRTTI` (Xbox PDB): the address of the class's
/// run-time type information.
pub fn bs_scissor_tri_shape_get_rtti(_e: &mut Engine, _this: Shape) -> u32 {
    BS_SCISSOR_TRI_SHAPE_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c5_ceb0,
            fn_00c5ceb0(Ptr<BSScissorTriShape>) -> Ptr<BSScissorTriShape>
        ),
        entry!(
            0x00c5_cf30,
            bs_scissor_tri_shape_bs_scissor_tri_shape(
                Ptr<BSScissorTriShape>,
                u16,
                u32,
                u32,
                u32,
                u32,
                u16,
                u32,
                u16,
                u32,
                i32,
                i32,
                i32,
                i32,
            ) -> Ptr<BSScissorTriShape>
        ),
        entry!(0x00c5_cfb0, fn_00c5cfb0(Ptr<BSScissorTriShape>)),
        entry!(
            0x00c5_cfd0,
            fn_00c5cfd0(Ptr<BSScissorTriShape>, i32, i32, i32, i32)
        ),
        entry!(
            0x00c5_d010,
            bs_scissor_tri_shape_create_clone(
                Ptr<BSScissorTriShape>,
                u32,
            ) -> Ptr<BSScissorTriShape>
        ),
        entry!(
            0x00c5_d0a0,
            fn_00c5d0a0(Ptr<BSScissorTriShape>, Ptr<BSScissorTriShape>, u32)
        ),
        entry!(
            0x00c5_d0f0,
            bs_scissor_tri_shape_get_viewer_strings(Ptr<BSScissorTriShape>, Ptr)
        ),
        entry!(
            0x00c5_d110,
            bs_scissor_tri_shape_render_immediate(Ptr<BSScissorTriShape>, Ptr)
        ),
        entry!(
            0x00c5_d260,
            bs_scissor_tri_shape_scalar_deleting_destructor(
                Ptr<BSScissorTriShape>,
                u32,
            ) -> Ptr<BSScissorTriShape>
        ),
        entry!(
            0x00c5_d2a0,
            bs_scissor_tri_shape_get_rtti(Ptr<BSScissorTriShape>) -> u32
        ),
    ]
}
