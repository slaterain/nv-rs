//! The members of `BSResizableTriShape` and `BSSegmentedTriShape` (Xbox PDB) beside their draws:
//! RTTI getters, constructors, scalar deleting destructors, clones, stream loads and saves, viewer
//! strings, the resizable shape's bounds and the segmented shape's segment switches; and
//! `NiAccumulator`'s RTTI getter and scalar deleting destructor.
//!
//! Every read, store and call stays the exe's, in its order. Typed calls: the triangle shape's
//! `OnlyRenderImmediate` (`00a74600`), the segment merge (`00a87040`), this module's own member
//! copy (`00a871a0`), the process family's array `SetAt` (`0096ae90`) and the culling family's
//! `NiBound::Update` (`00a7fdd0`). The callees outside the family go by address; the virtual call in
//! `UpdateWorldBound` (slot 0x78) stays virtual. The only floats are bound radii moved through
//! `FLD`/`FST`, which quiet a signalling NaN and round nothing.

use super::layout::{BSSegmentedTriShape, Segment};
use super::{shapes, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The `NiRTTI` records of `BSResizableTriShape`, `BSSegmentedTriShape` and `NiAccumulator`.
const RESIZABLE_RTTI: u32 = 0x011f_5b34;
const SEGMENTED_RTTI: u32 = 0x011f_5b40;
const ACCUMULATOR_RTTI: u32 = 0x011f_6060;
/// The classes' vtables and sizes.
const RESIZABLE_VTABLE: u32 = 0x0109_e704;
const RESIZABLE_SIZE: u32 = 0xd8;
const SEGMENTED_VTABLE: u32 = 0x0109_e834;
const SEGMENTED_SIZE: u32 = 0xd0;
const ACCUMULATOR_VTABLE: u32 = 0x010a_2304;
const ACCUMULATOR_SIZE: u32 = 0xc;
/// The scalar deleting destructors' flag that frees the object.
const DELETE_FREES: u32 = 1;

/// `NiAVObject`'s world bound pointer (+0x20) and world transform (+0x68); `NiGeometry`'s model
/// data (+0xb8); `BSResizableTriShape`'s `uiNumPrimitives` (+0xc4) and `LocalBound` (+0xc8, an
/// `NiBound`: centre x, y, z, radius); `NiTriBasedGeomData`'s triangle count (+0x40).
const WORLD_BOUND: u32 = 0x20;
const WORLD_TRANSFORM: u32 = 0x68;
const MODEL_DATA: u32 = 0xb8;
const NUM_PRIMITIVES: u32 = 0xc4;
const LOCAL_BOUND: u32 = 0xc8;
const DATA_TRIANGLES: u32 = 0x40;
/// An `NiBound`'s words: centre x, y, z and radius.
const BOUND_Y: u32 = 4;
const BOUND_Z: u32 = 8;
const BOUND_RADIUS: u32 = 0xc;
const BOUND_SIZE: u32 = 0x10;
/// `BSSegmentedTriShape::iNumSegments`, as the stream reads and writes it.
const NUM_SEGMENTS: u32 = 0xc8;
const SEGMENT_SIZE: u32 = 0x14;
/// A segment's `iNumPrimitives`, as the stream reads and writes it.
const SEGMENT_PRIMITIVES: u32 = 4;
const WORD_SIZE: u32 = 4;
const BYTE_SIZE: u32 = 1;
const SEGMENT_WORDS: u32 = SEGMENT_SIZE / WORD_SIZE;

/// The jump targets of the resizable shape's thunks (`LinkObject`, `RegisterStreamables`,
/// `IsEqual`; the engine map names them `NiParticleMeshes`', folded code).
const LINK_OBJECT: u32 = 0x00a9_8eb0;
const REGISTER_STREAMABLES: u32 = 0x00a7_4500;
const IS_EQUAL: u32 = 0x00a7_4510;
/// `NiTriShape`'s `RenderImmediate`, destructor body, constructor with data, default constructor,
/// member copy and `GetViewerStrings`; the base `SaveBinary` and `LoadBinary`.
const TRI_SHAPE_RENDER_IMMEDIATE: u32 = 0x00a7_45c0;
const TRI_SHAPE_DESTRUCT: u32 = 0x00a8_9760;
const TRI_SHAPE_NEW_WITH_DATA: u32 = 0x00a7_4480;
const TRI_SHAPE_NEW: u32 = 0x00a7_44a0;
const TRI_SHAPE_COPY_MEMBERS: u32 = 0x00a7_44c0;
const TRI_SHAPE_VIEWER_STRINGS: u32 = 0x00a7_4690;
const BASE_SAVE_BINARY: u32 = 0x00a7_1d10;
const BASE_LOAD_BINARY: u32 = 0x00a9_8ea0;
/// `NiObject`'s destructor body.
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
/// `NiNew`'s allocator (`cdecl(size)`) and the sized free (`cdecl(block, size)`); the
/// `MemoryManager` singleton with its `Allocate` and `Deallocate` (`thiscall`, one word).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_FREE_SIZED: u32 = 0x00aa_1460;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The default bound's centre and the object's slot that takes a new world bound block.
const DEFAULT_BOUND_CENTER: u32 = 0x011f_426c;
const SLOT_SET_WORLD_BOUND: u32 = 0x78;
/// `NiStream`'s input (+0x24c) and output (+0x250); a binary stream's position (+4), read (+8) and
/// write (+0xc) functions (`cdecl(stream, buffer, size, element sizes, element count)`).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_POSITION: u32 = 4;
const BINARY_READ: u32 = 8;
const BINARY_WRITE: u32 = 0xc;
/// A stream's side: where its binary stream is and where that keeps the function to call.
type Side = (u32, u32);
const READ: Side = (STREAM_INPUT, BINARY_READ);
const WRITE: Side = (STREAM_OUTPUT, BINARY_WRITE);
/// The string array's capacity (+8), count (+0xa) and growth (+0xe) and its `SetSize`;
/// `NiGetViewerString` (a name) and its unsigned overload (a label and a word).
const STRINGS_CAPACITY: u32 = 8;
const STRINGS_COUNT: u32 = 0xa;
const STRINGS_GROWTH: u32 = 0xe;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
/// `"Num Active Primitives"`, `"Num Segments"`, `"Enabled Segment"`, `"Disabled Segment"`,
/// `"Empty Segments"`.
const TEXT_NUM_ACTIVE_PRIMITIVES: u32 = 0x0109_e800;
const TEXT_NUM_SEGMENTS: u32 = 0x0109_e95c;
const TEXT_ENABLED_SEGMENT: u32 = 0x0109_e94c;
const TEXT_DISABLED_SEGMENT: u32 = 0x0109_e938;
const TEXT_EMPTY_SEGMENTS: u32 = 0x0109_e928;

// ---- BSResizableTriShape ----

// Typed from 00a86d20
/// `BSResizableTriShape::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn resizable_rtti(_e: &mut Engine) -> u32 {
    RESIZABLE_RTTI
}

// Typed from 00a86d30
/// `BSResizableTriShape::GetWorldBound` (engine map), `thiscall(this)`: the address of `LocalBound`.
pub fn resizable_world_bound(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(LOCAL_BOUND)
}

// Typed from 00a86d40
/// `BSResizableTriShape::LinkObject` (Xbox PDB), `thiscall(this, stream)`: a jump to `00a98eb0`.
pub fn resizable_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT, &args![this, stream]);
}

// Typed from 00a86d50
/// `BSResizableTriShape::SetLocalBound` (Xbox PDB), `thiscall(this, x, y, z, radius)`, `RET 0x10`:
/// `LocalBound` and the world bound set.
pub fn resizable_set_local_bound(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32, radius: u32) {
    let base = this.addr();
    let radius = x87_quiet_bits(radius);
    e.mem.set_u32(base + LOCAL_BOUND + BOUND_RADIUS, radius);
    e.mem.set_u32(base + LOCAL_BOUND, x);
    e.mem.set_u32(base + LOCAL_BOUND + BOUND_Y, y);
    e.mem.set_u32(base + LOCAL_BOUND + BOUND_Z, z);
    let bound = e.mem.u32(base + WORLD_BOUND);
    e.mem.set_u32(bound, x);
    e.mem.set_u32(bound + BOUND_Y, y);
    e.mem.set_u32(bound + BOUND_RADIUS, radius);
    e.mem.set_u32(bound + BOUND_Z, z);
}

// Typed from 00a86da0
/// `BSResizableTriShape`'s scalar deleting destructor (Xbox PDB), `thiscall(this, flags)`, `RET 4`.
pub fn resizable_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), RESIZABLE_VTABLE);
    e.call(TRI_SHAPE_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags, RESIZABLE_SIZE)
}

// Typed from 00a86dd0
/// `BSResizableTriShape`'s constructor with the geometry data, `thiscall(this, data)`, `RET 4`.
pub fn resizable_new_with_data(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    e.call(TRI_SHAPE_NEW_WITH_DATA, &args![this, data]);
    e.mem.set_u32(this.addr(), RESIZABLE_VTABLE);
    e.mem.set_u32(this.addr() + NUM_PRIMITIVES, 0);
    this
}

/// `LocalBound` copied into the world bound, the radius through `FLD`/`FSTP`.
fn copy_bound_to_world(e: &mut Engine, this: u32) {
    let x = e.mem.u32(this + LOCAL_BOUND);
    let radius = x87_quiet_bits(e.mem.u32(this + LOCAL_BOUND + BOUND_RADIUS));
    let bound = e.mem.u32(this + WORLD_BOUND);
    e.mem.set_u32(bound, x);
    let y = e.mem.u32(this + LOCAL_BOUND + BOUND_Y);
    e.mem.set_u32(bound + BOUND_Y, y);
    let z = e.mem.u32(this + LOCAL_BOUND + BOUND_Z);
    e.mem.set_u32(bound + BOUND_RADIUS, radius);
    e.mem.set_u32(bound + BOUND_Z, z);
}

// Typed from 00a86e00
/// `BSResizableTriShape::RenderImmediate` (Xbox PDB), `thiscall(this, renderer)`: the bound
/// copied, then a jump to `NiTriShape::RenderImmediate` (`00a745c0`).
pub fn resizable_render_immediate(e: &mut Engine, this: Ptr, renderer: Ptr) {
    copy_bound_to_world(e, this.addr());
    e.call(TRI_SHAPE_RENDER_IMMEDIATE, &args![this, renderer]);
}

// Typed from 00a86e40
/// `BSResizableTriShape::OnlyRenderImmediate` (Xbox PDB), `thiscall(this, renderer)`: the bound
/// copied, then a jump to `NiTriShape::OnlyRenderImmediate` (`00a74600`).
pub fn resizable_only_render_immediate(e: &mut Engine, this: Ptr, renderer: Ptr) {
    copy_bound_to_world(e, this.addr());
    typed_call!(
        FAMILY,
        0x00a7_4600,
        shapes::tri_shape_render_immediate(e, this, renderer)
    );
}

// Typed from 00a86e80
/// `BSResizableTriShape::CreateClone` (Xbox PDB), `thiscall(this, cloning)`, `RET 4`. The count is
/// stored through a null clone when the allocation fails, as the exe does.
pub fn resizable_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![RESIZABLE_SIZE]).u32();
    let clone = if block == 0 {
        0
    } else {
        e.call(TRI_SHAPE_NEW, &args![block]);
        e.mem.set_u32(block, RESIZABLE_VTABLE);
        block
    };
    e.call(TRI_SHAPE_COPY_MEMBERS, &args![this, clone, cloning]);
    let count = e.mem.u32(this.addr() + NUM_PRIMITIVES);
    e.mem.set_u32(clone.wrapping_add(NUM_PRIMITIVES), count);
    clone
}

/// One element of `size` bytes through the stream's input or output: its function called with the
/// element size in the stack word `sizes`, the bytes it answers added to its position.
fn stream_move(e: &mut Engine, stream: Ptr, side: Side, buffer: u32, size: u32, sizes: u32) {
    let (binary_offset, function_offset) = side;
    let binary = e.mem.u32(stream.addr().wrapping_add(binary_offset));
    let function = e.mem.u32(binary.wrapping_add(function_offset));
    e.mem.set_u32(sizes, size);
    let done = e
        .call(function, &args![binary, buffer, size, sizes, 1u32])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_POSITION),
        position.wrapping_add(done),
    );
}

// Typed from 00a86ed0
/// `BSResizableTriShape::SaveBinary` (Xbox PDB), `thiscall(this, stream)`, `RET 4`: the base save,
/// then `uiNumPrimitives`, its element size held in the argument's stack word.
pub fn resizable_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.with_stack(WORD_SIZE, |e, sizes| {
        stream_move(
            e,
            stream,
            WRITE,
            this.addr() + NUM_PRIMITIVES,
            WORD_SIZE,
            sizes.addr(),
        );
    });
}

// Typed from 00a86f10
/// `BSResizableTriShape::LoadBinary` (Xbox PDB), `thiscall(this, stream)`, `RET 4`: the base load,
/// then `uiNumPrimitives`, its element size held in the argument's stack word.
pub fn resizable_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    e.with_stack(WORD_SIZE, |e, sizes| {
        stream_move(
            e,
            stream,
            READ,
            this.addr() + NUM_PRIMITIVES,
            WORD_SIZE,
            sizes.addr(),
        );
    });
}

/// The string word at `slot` added at the array's end (`SetSize` first when it is full).
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let index = u32::from(e.mem.u16(strings + STRINGS_COUNT));
    if index >= u32::from(e.mem.u16(strings + STRINGS_CAPACITY)) {
        let grow = u32::from(e.mem.u16(strings + STRINGS_GROWTH));
        e.call(STRINGS_SET_SIZE, &args![strings, grow.wrapping_add(index)]);
    }
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(e, Ptr::new(strings), index, Ptr::new(slot))
    );
}

/// A viewer string made by `NiGetViewerString_ov8` from `label` and `word`, held in `slot` and added.
fn add_unsigned_string(e: &mut Engine, strings: u32, slot: u32, label: u32, word: u32) {
    let text = e.call(VIEWER_STRING_UNSIGNED, &args![label, word]).u32();
    e.mem.set_u32(slot, text);
    add_viewer_string(e, strings, slot);
}

/// The class name (the first word of its `NiRTTI`) held in `slot` and added.
fn add_class_name(e: &mut Engine, strings: u32, slot: u32, rtti: u32) {
    let class_name = e.mem.u32(rtti);
    let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
    e.mem.set_u32(slot, text);
    add_viewer_string(e, strings, slot);
}

// Typed from 00a86f50
/// `BSResizableTriShape::GetViewerStrings` (Xbox PDB), `thiscall(this, strings)`, `RET 4`: the
/// base's strings, the class name and `uiNumPrimitives`, each held in the argument's stack word.
pub fn resizable_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(TRI_SHAPE_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(WORD_SIZE, |e, slot| {
        add_class_name(e, strings.addr(), slot.addr(), RESIZABLE_RTTI);
        let count = e.mem.u32(this.addr() + NUM_PRIMITIVES);
        add_unsigned_string(
            e,
            strings.addr(),
            slot.addr(),
            TEXT_NUM_ACTIVE_PRIMITIVES,
            count,
        );
    });
}

// Typed from 00a87190
/// `BSResizableTriShape::RegisterStreamables` (Xbox PDB), `thiscall(this, stream)`: a jump to
/// `00a74500`.
pub fn resizable_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(REGISTER_STREAMABLES, &args![this, stream]).bool()
}

// Typed from 00a877f0
/// `BSResizableTriShape::IsEqual` (Xbox PDB), `thiscall(this, other)`: a jump to `00a74510`.
pub fn resizable_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(IS_EQUAL, &args![this, other]).bool()
}

// Typed from 00c1a4a0
/// `BSResizableTriShape::UpdateWorldBound` (Xbox PDB), `thiscall(this)`: without a world bound, a
/// block from `MemoryManager::Allocate` handed to slot 0x78 and given the default centre and a
/// zero radius; then `NiBound::Update` from `LocalBound` and the world transform.
pub fn resizable_update_world_bound(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + WORLD_BOUND) == 0 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, BOUND_SIZE])
            .u32();
        e.vcall(base, SLOT_SET_WORLD_BOUND, &args![block]);
        let bound = e.mem.u32(base + WORLD_BOUND);
        for word in [0, BOUND_Y, BOUND_Z] {
            let value = e.mem.u32(DEFAULT_BOUND_CENTER + word);
            e.mem.set_u32(bound + word, value);
        }
        e.mem.set_u32(bound + BOUND_RADIUS, 0.0f32.to_bits());
    }
    let bound = e.mem.u32(base + WORLD_BOUND);
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_fdd0,
        crate::culling::update::bound_update(
            e,
            Ptr::new(bound),
            Ptr::new(base + LOCAL_BOUND),
            Ptr::new(base + WORLD_TRANSFORM)
        )
    );
}

// ---- BSSegmentedTriShape ----

/// Segment `index` of the shape's array, the array read each time as the exe reads it.
fn segment(e: &Engine, this: Ptr<BSSegmentedTriShape>, index: u32) -> Ptr<Segment> {
    let segments = e.get(this, BSSegmentedTriShape::pSegments);
    Ptr::new(segments.wrapping_add(index.wrapping_mul(SEGMENT_SIZE)))
}

/// The byte size of `count` segments, all ones when it overflows (the exe's `MUL`, `SETO`, `OR`).
fn segments_size(count: u32) -> u32 {
    count.saturating_mul(SEGMENT_SIZE)
}

// Typed from 00a86fe0
/// `BSSegmentedTriShape::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn segmented_rtti(_e: &mut Engine) -> u32 {
    SEGMENTED_RTTI
}

// Typed from 00a86ff0
/// `BSSegmentedTriShape::EnableSegment` (Xbox PDB), `thiscall(this, index)`, `RET 4`.
pub fn enable_segment(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, index: u32) {
    let at = segment(e, this, index);
    let enabled = e.get(at, Segment::iNumPrimitives) != 0;
    e.set(at, Segment::bEnabled, u8::from(enabled));
    e.set(this, BSSegmentedTriShape::bSegmentsChanged, 1);
}

// Typed from 00a87020
/// `BSSegmentedTriShape::DisableSegment` (Xbox PDB), `thiscall(this, index)`, `RET 4`.
pub fn disable_segment(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, index: u32) {
    let at = segment(e, this, index);
    e.set(at, Segment::bEnabled, 0);
    e.set(this, BSSegmentedTriShape::bSegmentsChanged, 1);
}

// Typed from 00a87120
/// `BSSegmentedTriShape::RenderImmediate` (Xbox PDB), `thiscall(this, renderer)`: the segments
/// merged, then a jump to `NiTriShape::RenderImmediate` (`00a745c0`).
pub fn segmented_render_immediate(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, renderer: Ptr) {
    typed_call!(FAMILY, 0x00a8_7040, shapes::merge_enabled_segments(e, this));
    e.call(TRI_SHAPE_RENDER_IMMEDIATE, &args![this, renderer]);
}

/// A new shape's own fields: the class's vtable, no segments, not changed.
fn clear_new_segmented(e: &mut Engine, this: Ptr<BSSegmentedTriShape>) {
    e.mem.set_u32(this.addr(), SEGMENTED_VTABLE);
    e.set(this, BSSegmentedTriShape::pSegments, 0);
    e.set(this, BSSegmentedTriShape::iNumSegments, 0);
    e.set(this, BSSegmentedTriShape::bSegmentsChanged, 0);
}

// Typed from 00a87140
/// The `BSSegmentedTriShape` factory (`cdecl()`, unnamed in the map; it stores the class's vtable):
/// a new shape, or null when the allocation fails.
pub fn segmented_new(e: &mut Engine) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![SEGMENTED_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    e.call(TRI_SHAPE_NEW, &args![block]);
    clear_new_segmented(e, Ptr::new(block));
    block
}

// Typed from 00a871a0
/// `BSSegmentedTriShape`'s member copy (unnamed in the map), `thiscall(this, clone, cloning)`,
/// `RET 8`: the base copy, the clone's old segments given back (the pointer kept), then this
/// shape's count, changed flag and a copy of its segments, or no segments.
pub fn segmented_copy_members(
    e: &mut Engine,
    this: Ptr<BSSegmentedTriShape>,
    clone: Ptr<BSSegmentedTriShape>,
    cloning: Ptr,
) {
    e.call(TRI_SHAPE_COPY_MEMBERS, &args![this, clone, cloning]);
    let old = e.get(clone, BSSegmentedTriShape::pSegments);
    if old != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, old]);
    }
    if e.get(this, BSSegmentedTriShape::pSegments) == 0 {
        e.set(clone, BSSegmentedTriShape::pSegments, 0);
        e.set(clone, BSSegmentedTriShape::iNumSegments, 0);
        return;
    }
    let count = e.get(this, BSSegmentedTriShape::iNumSegments);
    e.set(clone, BSSegmentedTriShape::iNumSegments, count);
    let changed = e.get(this, BSSegmentedTriShape::bSegmentsChanged);
    e.set(clone, BSSegmentedTriShape::bSegmentsChanged, changed);
    let size = segments_size(e.get(this, BSSegmentedTriShape::iNumSegments));
    let segments = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.set(clone, BSSegmentedTriShape::pSegments, segments);
    let mut index = 0u32;
    while index < e.get(this, BSSegmentedTriShape::iNumSegments) {
        let from = segment(e, this, index).addr();
        let to = segment(e, clone, index).addr();
        for word in 0..SEGMENT_WORDS {
            let value = e.mem.u32(from.wrapping_add(WORD_SIZE * word));
            e.mem.set_u32(to.wrapping_add(WORD_SIZE * word), value);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00a87290
/// `BSSegmentedTriShape`'s scalar deleting destructor (Xbox PDB), `thiscall(this, flags)`, `RET 4`:
/// the segments given back (null too), then `NiTriShape`'s destructor body.
pub fn segmented_delete(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, flags: u32) -> Ptr {
    let segments = e.get(this, BSSegmentedTriShape::pSegments);
    e.mem.set_u32(this.addr(), SEGMENTED_VTABLE);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, segments]);
    e.call(TRI_SHAPE_DESTRUCT, &args![this]);
    free_if_asked(e, Ptr::new(this.addr()), flags, SEGMENTED_SIZE)
}

// Typed from 00a872d0
/// `BSSegmentedTriShape::EnableAllSegments` (Xbox PDB), `thiscall(this)`: the first segment one
/// merged segment of all the model data's triangles, the others off after the merge and enabled
/// when they have primitives.
pub fn enable_all_segments(e: &mut Engine, this: Ptr<BSSegmentedTriShape>) {
    let first = segment(e, this, 0);
    e.set(first, Segment::bEnabledPostMerge, 1);
    let data = e.mem.u32(this.addr() + MODEL_DATA);
    let triangles = u32::from(e.mem.u16(data.wrapping_add(DATA_TRIANGLES)));
    let first = segment(e, this, 0);
    e.set(first, Segment::iNumPrimitivesMerged, triangles);
    let mut index = 1u32;
    while index < e.get(this, BSSegmentedTriShape::iNumSegments) {
        let at = segment(e, this, index);
        e.set(at, Segment::bEnabledPostMerge, 0);
        let at = segment(e, this, index);
        if e.get(at, Segment::iNumPrimitives) != 0 {
            e.set(at, Segment::bEnabled, 1);
        }
        index += 1;
    }
    e.set(this, BSSegmentedTriShape::bSegmentsChanged, 0);
}

// Typed from 00a87340
/// `BSSegmentedTriShape::CreateClone` (Xbox PDB), `thiscall(this, cloning)`, `RET 4`: a new shape
/// and the members copied into it; when the allocation fails the copy still runs, into null.
pub fn segmented_create_clone(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, cloning: Ptr) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![SEGMENTED_SIZE]).u32();
    let clone = Ptr::<BSSegmentedTriShape>::new(block);
    if block != 0 {
        e.call(TRI_SHAPE_NEW, &args![block]);
        clear_new_segmented(e, clone);
    }
    typed_call!(
        FAMILY,
        0x00a8_71a0,
        segmented_copy_members(e, this, clone, cloning)
    );
    block
}

// Typed from 00a873b0
/// `BSSegmentedTriShape::LoadBinary` (Xbox PDB), `thiscall(this, stream)`, `RET 4`: the base load,
/// the old segments given back, the count and a new array; per segment a byte read and dropped
/// (into the argument's stack word), the start index and primitive count, off, the merged count
/// its own (and the start 0 with no primitives). Marked changed. The count's element size is held
/// in the argument word; the three per-segment reads share one local size word.
pub fn segmented_load_binary(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let old = e.get(this, BSSegmentedTriShape::pSegments);
    if old != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, old]);
    }
    // The shared per-segment size word (+0), the return address's place (+4) and the argument
    // word (+8), as the exe's frame has them.
    e.with_stack(3 * WORD_SIZE, |e, frame| {
        let sizes = frame.addr();
        let argument = frame.addr() + 2 * WORD_SIZE;
        e.mem.set_u32(argument, stream.addr());
        let count_at = this.addr() + NUM_SEGMENTS;
        stream_move(e, stream, READ, count_at, WORD_SIZE, argument);
        let size = segments_size(e.get(this, BSSegmentedTriShape::iNumSegments));
        let segments = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        e.set(this, BSSegmentedTriShape::pSegments, segments);
        let mut index = 0u32;
        while index < e.get(this, BSSegmentedTriShape::iNumSegments) {
            stream_move(e, stream, READ, argument, BYTE_SIZE, sizes);
            let at = segment(e, this, index).addr();
            stream_move(e, stream, READ, at, WORD_SIZE, sizes);
            let at = segment(e, this, index).addr();
            let primitives_at = at.wrapping_add(SEGMENT_PRIMITIVES);
            stream_move(e, stream, READ, primitives_at, WORD_SIZE, sizes);
            let at = segment(e, this, index);
            e.set(at, Segment::bEnabled, 0);
            let at = segment(e, this, index);
            let primitives = e.get(at, Segment::iNumPrimitives);
            e.set(at, Segment::iNumPrimitivesMerged, primitives);
            if primitives == 0 {
                let at = segment(e, this, index);
                e.set(at, Segment::iStartIndex, 0);
            }
            index += 1;
        }
    });
    e.set(this, BSSegmentedTriShape::bSegmentsChanged, 1);
}

// Typed from 00a87520
/// `BSSegmentedTriShape::SaveBinary` (Xbox PDB), `thiscall(this, stream)`, `RET 4`: the base save,
/// the count, then per segment a zero byte (the argument word's low byte, its size in a local
/// word), the start index and the primitive count (their size in the argument word).
pub fn segmented_save_binary(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    // The local word (+0) and the argument word (+4).
    e.with_stack(2 * WORD_SIZE, |e, frame| {
        let local = frame.addr();
        let argument = frame.addr() + WORD_SIZE;
        e.mem.set_u32(argument, stream.addr());
        let count_at = this.addr() + NUM_SEGMENTS;
        stream_move(e, stream, WRITE, count_at, WORD_SIZE, argument);
        let mut index = 0u32;
        while index < e.get(this, BSSegmentedTriShape::iNumSegments) {
            e.mem.set_u8(argument, 0);
            stream_move(e, stream, WRITE, argument, BYTE_SIZE, local);
            let at = segment(e, this, index).addr();
            stream_move(e, stream, WRITE, at, WORD_SIZE, argument);
            let at = segment(e, this, index).addr();
            stream_move(
                e,
                stream,
                WRITE,
                at.wrapping_add(SEGMENT_PRIMITIVES),
                WORD_SIZE,
                argument,
            );
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00a87620
/// `BSSegmentedTriShape::GetViewerStrings` (Xbox PDB), `thiscall(this, strings)`, `RET 4`: the
/// base's strings, the class name and the segment count; with segments, each with primitives as
/// enabled or disabled with its index (held in a local word), then the count of empty ones. The
/// other strings and the running segment offset share the argument's stack word.
pub fn segmented_viewer_strings(e: &mut Engine, this: Ptr<BSSegmentedTriShape>, strings: Ptr) {
    let list = strings.addr();
    e.call(TRI_SHAPE_VIEWER_STRINGS, &args![this, strings]);
    // The empty count (+0), the segment string (+4) and the argument word (+8).
    e.with_stack(3 * WORD_SIZE, |e, frame| {
        let empty = frame.addr();
        let local = frame.addr() + WORD_SIZE;
        let argument = frame.addr() + 2 * WORD_SIZE;
        add_class_name(e, list, argument, SEGMENTED_RTTI);
        let count = e.get(this, BSSegmentedTriShape::iNumSegments);
        add_unsigned_string(e, list, argument, TEXT_NUM_SEGMENTS, count);
        if e.get(this, BSSegmentedTriShape::pSegments) == 0 {
            return;
        }
        e.mem.set_u32(empty, 0);
        let mut index = 0u32;
        if e.get(this, BSSegmentedTriShape::iNumSegments) != 0 {
            e.mem.set_u32(argument, 0);
            while index < e.get(this, BSSegmentedTriShape::iNumSegments) {
                let offset = e.mem.u32(argument);
                let at = Ptr::<Segment>::new(
                    offset.wrapping_add(e.get(this, BSSegmentedTriShape::pSegments)),
                );
                if e.get(at, Segment::iNumPrimitives) == 0 {
                    let count = e.mem.u32(empty).wrapping_add(1);
                    e.mem.set_u32(empty, count);
                } else {
                    let label = if e.get(at, Segment::bEnabled) != 0 {
                        TEXT_ENABLED_SEGMENT
                    } else {
                        TEXT_DISABLED_SEGMENT
                    };
                    add_unsigned_string(e, list, local, label, index);
                }
                let offset = e.mem.u32(argument).wrapping_add(SEGMENT_SIZE);
                e.mem.set_u32(argument, offset);
                index = index.wrapping_add(1);
            }
        }
        let count = e.mem.u32(empty);
        add_unsigned_string(e, list, argument, TEXT_EMPTY_SEGMENTS, count);
    });
}

// ---- NiAccumulator ----

// Typed from 00aa0b00
/// `NiAccumulator::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn accumulator_rtti(_e: &mut Engine) -> u32 {
    ACCUMULATOR_RTTI
}

// Typed from 00aa0b10
/// `NiAccumulator`'s scalar deleting destructor (Xbox PDB), `thiscall(this, flags)`, `RET 4`: the
/// class's vtable, then `NiObject`'s destructor body.
pub fn accumulator_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), ACCUMULATOR_VTABLE);
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags, ACCUMULATOR_SIZE)
}

/// A scalar deleting destructor's end: the flag frees the `size` bytes of `this`.
fn free_if_asked(e: &mut Engine, this: Ptr, flags: u32, size: u32) -> Ptr {
    if flags & DELETE_FREES != 0 {
        e.call(NI_FREE_SIZED, &args![this, size]);
    }
    this
}
