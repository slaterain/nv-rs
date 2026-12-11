//! `NiPalette`: its list of every palette, constructors, assignment, equality, creation, deleting
//! destructor, binary load and save, and viewer strings.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiPalette::ms_RTTI` (the class's `NiRTTI` record).
const NI_PALETTE_RTTI: u32 = 0x011f_5c08;

image! {
    /// `NiPalette` (Xbox PDB) fields as the PC code reads them, 0x24 bytes.
    pub struct NiPalette / NiPaletteImage: 0x24 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `m_bAlpha` (Xbox PDB), a byte.
        0x08 m_bAlpha: u8,
        0x09 padding_09: [u8; 3],
        /// `m_uiEntries` (Xbox PDB).
        0x0c m_uiEntries: u32,
        /// `m_uiRevID` (Xbox PDB).
        0x10 m_uiRevID: u32,
        /// `m_pkPalette` (Xbox PDB), four bytes per entry.
        0x14 m_pkPalette: u32,
        /// The renderer data, deleted through its vtable slot 0.
        0x18 m_pkRendererData: u32,
        /// The links of the list of every palette.
        0x1c m_pkPrevious: u32,
        0x20 m_pkNext: u32,
    }
}

/// `NiPalette`'s vtable (`0109f3fc`).
const NI_PALETTE_VTABLE: u32 = 0x0109_f3fc;
/// The list of every palette: its critical section (`011f5c80`), head (`011f5c00`) and tail
/// (`011f5c04`).
const LIST_LOCK: u32 = 0x011f_5c80;
const LIST_HEAD: u32 = 0x011f_5c00;
const LIST_TAIL: u32 = 0x011f_5c04;
/// Import slots of `EnterCriticalSection` and `LeaveCriticalSection` (`stdcall`, one word).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// `NiObject`'s constructor (`00a5d3a0`), destructor body (`00a5d3d0`), `IsEqual`
/// (`00a5d470`) and `LoadBinary` (`00a5d610`), and the empty `00a89af0` the palette's
/// `SaveBinary` starts with (all `thiscall`).
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const BASE_SAVE_BINARY: u32 = 0x00a8_9af0;
/// The memory manager singleton (`011f6238`) with its `Allocate` (`00aa3e40`) and
/// `Deallocate` (`00aa4060`), both `thiscall` with one word.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The Ni allocator (`00aa13e0`, `cdecl`, the size), the sized delete (`00aa1460`, `cdecl`:
/// pointer, size) and `memcpy` (`00ec44d0`, `cdecl`: destination, source, size).
const NI_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const MEMCPY: u32 = 0x00ec_44d0;
/// `NiRenderer::ms_pkRenderer` (`011f4748`), told about a palette through its virtual
/// +0x150 (the palette).
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const RENDERER_PALETTE_SLOT: u32 = 0x150;

/// `count * 4` as the code sizes the entry block: `0xffffffff` when the product overflows.
fn entry_bytes(count: u32) -> u32 {
    count.saturating_mul(4)
}

fn memory_allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn memory_deallocate(e: &mut Engine, block: u32) {
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

/// Tells the renderer (when there is one) about the palette (its virtual +0x150).
fn notify_renderer(e: &mut Engine, palette: u32) {
    let renderer = e.mem.u32(RENDERER_INSTANCE);
    if renderer != 0 {
        e.vcall(renderer, RENDERER_PALETTE_SLOT, &args![palette]);
    }
}

// Typed from 00a8af40
/// `NiPalette::IsEqual` (Xbox PDB): `NiObject::IsEqual`, the same alpha byte and entry count,
/// then the entries compared as the inlined `memcmp` does. The compiler made its length
/// `entries * 4 != 0` (0 or 1), so at most the first byte is compared.
pub fn is_equal(e: &mut Engine, this: Ptr<NiPalette>, other: Ptr<NiPalette>) -> bool {
    let (a, b) = (this.addr(), other.addr());
    if !e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.mem.u8(a + 8) != e.mem.u8(b + 8) {
        return false;
    }
    let count = e.mem.u32(a + 0xc);
    if count != e.mem.u32(b + 0xc) {
        return false;
    }
    let mut theirs = e.mem.u32(b + 0x14);
    let mut mine = e.mem.u32(a + 0x14);
    let mut length = u32::from(count.wrapping_mul(4) != 0);
    while length >= 4 {
        if e.mem.u32(mine) != e.mem.u32(theirs) {
            return false;
        }
        length -= 4;
        theirs = theirs.wrapping_add(4);
        mine = mine.wrapping_add(4);
    }
    for offset in 0..length.min(3) {
        if e.mem.u8(theirs.wrapping_add(offset)) != e.mem.u8(mine.wrapping_add(offset)) {
            return false;
        }
    }
    true
}

// Typed from 00a8afc0
/// Unnamed in the engine map (`thiscall` on a palette, no stack words): adds the palette at
/// the tail of the list of every palette (head `011f5c00`, tail `011f5c04`, links +0x1c and
/// +0x20) under its critical section (`011f5c80`).
pub fn palette_list_add(e: &mut Engine, this: Ptr<NiPalette>) {
    let palette = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![LIST_LOCK]);
    if e.mem.u32(LIST_HEAD) == 0 {
        e.mem.set_u32(LIST_HEAD, palette);
    }
    let tail = e.mem.u32(LIST_TAIL);
    if tail != 0 {
        e.mem.set_u32(tail + 0x20, palette);
        let tail = e.mem.u32(LIST_TAIL);
        e.mem.set_u32(palette + 0x1c, tail);
    } else {
        e.mem.set_u32(palette + 0x1c, 0);
    }
    e.mem.set_u32(LIST_TAIL, palette);
    e.mem.set_u32(palette + 0x20, 0);
    e.call(LEAVE_CRITICAL_SECTION, &args![LIST_LOCK]);
}

// Typed from 00a8b010
/// Unnamed in the engine map (`thiscall` on a palette, no stack words): takes the palette
/// out of the list of every palette ([`palette_list_add`]'s list) under its critical section.
pub fn palette_list_remove(e: &mut Engine, this: Ptr<NiPalette>) {
    let palette = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![LIST_LOCK]);
    if e.mem.u32(LIST_HEAD) == palette {
        let next = e.mem.u32(palette + 0x20);
        e.mem.set_u32(LIST_HEAD, next);
    }
    if e.mem.u32(LIST_TAIL) == palette {
        let previous = e.mem.u32(palette + 0x1c);
        e.mem.set_u32(LIST_TAIL, previous);
    }
    let previous = e.mem.u32(palette + 0x1c);
    if previous != 0 {
        let next = e.mem.u32(palette + 0x20);
        e.mem.set_u32(previous + 0x20, next);
    }
    let next = e.mem.u32(palette + 0x20);
    if next != 0 {
        let previous = e.mem.u32(palette + 0x1c);
        e.mem.set_u32(next + 0x1c, previous);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![LIST_LOCK]);
}

// Typed from 00a8b070
/// `NiPalette::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PALETTE_RTTI)
}

// Typed from 00a8b080
/// `NiPalette::NiPalette` (Xbox PDB; the copy constructor): `NiObject`'s constructor, the
/// vtable, the alpha byte and entry count of `other`, revision 1, a new entry block copied
/// from `other`'s (its count read again), no renderer data; the renderer is told and the
/// palette added to the list. Answers `this`.
pub fn copy_constructor(
    e: &mut Engine,
    this: Ptr<NiPalette>,
    other: Ptr<NiPalette>,
) -> Ptr<NiPalette> {
    let (palette, source) = (this.addr(), other.addr());
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(palette, NI_PALETTE_VTABLE);
    let alpha = e.mem.u8(source + 8);
    e.mem.set_u8(palette + 8, alpha);
    let count = e.mem.u32(source + 0xc);
    e.mem.set_u32(palette + 0xc, count);
    e.mem.set_u32(palette + 0x10, 1);
    let block = memory_allocate(e, entry_bytes(count));
    e.mem.set_u32(palette + 0x14, block);
    let bytes = e.mem.u32(source + 0xc).wrapping_mul(4);
    let entries = e.mem.u32(source + 0x14);
    e.call(MEMCPY, &args![block, entries, bytes]);
    e.mem.set_u32(palette + 0x18, 0);
    notify_renderer(e, palette);
    typed_call!(super::FAMILY, 0x00a8_afc0, palette_list_add(e, this));
    this
}

// Typed from 00a8b110
/// Unnamed in the engine map (`thiscall`, (alpha, entry count, entries); by its body the
/// `NiPalette` constructor from entries): `NiObject`'s constructor, the alpha byte (the
/// word's low byte) and count, the vtable, revision 1, a new entry block filled from
/// `entries`, no renderer data; the renderer is told and the palette added to the list.
/// Answers `this`.
#[allow(clippy::cast_possible_truncation)] // The exe stores the word's low byte.
pub fn from_entries(
    e: &mut Engine,
    this: Ptr<NiPalette>,
    alpha: u32,
    count: u32,
    entries: Ptr,
) -> Ptr<NiPalette> {
    let palette = this.addr();
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u8(palette + 8, alpha as u8);
    e.mem.set_u32(palette + 0xc, count);
    e.mem.set_u32(palette, NI_PALETTE_VTABLE);
    e.mem.set_u32(palette + 0x10, 1);
    let block = memory_allocate(e, entry_bytes(count));
    e.mem.set_u32(palette + 0x14, block);
    let bytes = e.mem.u32(palette + 0xc).wrapping_mul(4);
    e.call(MEMCPY, &args![block, entries, bytes]);
    e.mem.set_u32(palette + 0x18, 0);
    notify_renderer(e, palette);
    typed_call!(super::FAMILY, 0x00a8_afc0, palette_list_add(e, this));
    this
}

// Typed from 00a8b190
/// `NiPalette::operator=` (Xbox PDB): nothing when assigning to itself. Otherwise the
/// renderer data is deleted (its vtable slot 0 with 1) and cleared, the alpha byte copied,
/// the revision set to 1, the entry block replaced by a new one when the counts differ, and
/// `other`'s entries copied in. Answers `this`.
pub fn operator_assign(
    e: &mut Engine,
    this: Ptr<NiPalette>,
    other: Ptr<NiPalette>,
) -> Ptr<NiPalette> {
    let (palette, source) = (this.addr(), other.addr());
    if palette == source {
        return this;
    }
    let data = e.mem.u32(palette + 0x18);
    if data != 0 {
        e.vcall(data, 0, &args![1u32]);
        e.mem.set_u32(palette + 0x18, 0);
    }
    let alpha = e.mem.u8(source + 8);
    let count = e.mem.u32(palette + 0xc);
    e.mem.set_u8(palette + 8, alpha);
    e.mem.set_u32(palette + 0x10, 1);
    if count != e.mem.u32(source + 0xc) {
        let old = e.mem.u32(palette + 0x14);
        memory_deallocate(e, old);
        let count = e.mem.u32(source + 0xc);
        e.mem.set_u32(palette + 0xc, count);
        let block = memory_allocate(e, entry_bytes(count));
        e.mem.set_u32(palette + 0x14, block);
    }
    let bytes = e.mem.u32(source + 0xc).wrapping_mul(4);
    let entries = e.mem.u32(source + 0x14);
    let block = e.mem.u32(palette + 0x14);
    e.call(MEMCPY, &args![block, entries, bytes]);
    this
}

// Typed from 00a8b220
/// Unnamed in the engine map (a function Ghidra did not create; by its body the creation
/// function of `NiPalette`): allocates 0x24 bytes (`00aa13e0`) and, when that succeeds,
/// runs `NiObject`'s constructor, sets the vtable, no alpha, no entries, revision 1, no
/// renderer data, and adds the palette to the list. Answers the palette, or null.
pub fn create(e: &mut Engine) -> Ptr<NiPalette> {
    let palette = e.call(NI_NEW, &args![0x24u32]).u32();
    if palette == 0 {
        return Ptr::NULL;
    }
    e.call(NI_OBJECT_CONSTRUCT, &args![palette]);
    e.mem.set_u32(palette, NI_PALETTE_VTABLE);
    e.mem.set_u8(palette + 8, 0);
    e.mem.set_u32(palette + 0xc, 0);
    e.mem.set_u32(palette + 0x14, 0);
    e.mem.set_u32(palette + 0x10, 1);
    e.mem.set_u32(palette + 0x18, 0);
    typed_call!(
        super::FAMILY,
        0x00a8_afc0,
        palette_list_add(e, Ptr::new(palette))
    );
    Ptr::new(palette)
}

// Typed from 00a8b270
/// `NiPalette::_scalar_deleting_destructor_` (Xbox PDB): the vtable, the entry block given
/// back to the memory manager, the renderer data deleted (slot 0 with 1) when present, the
/// palette taken out of the list ([`palette_list_remove`]), `NiObject`'s destructor body, then the
/// sized delete of 0x24 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiPalette>,
    flags: u32,
) -> Ptr<NiPalette> {
    let palette = this.addr();
    let block = e.mem.u32(palette + 0x14);
    e.mem.set_u32(palette, NI_PALETTE_VTABLE);
    memory_deallocate(e, block);
    let data = e.mem.u32(palette + 0x18);
    if data != 0 {
        e.vcall(data, 0, &args![1u32]);
    }
    typed_call!(super::FAMILY, 0x00a8_b010, palette_list_remove(e, this));
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x24u32]);
    }
    this
}

/// One read from the stream's input (`NiStream` +0x24c, read function +8, position +4):
/// `size` bytes into `destination`, the component size word at `component` set first.
fn read(e: &mut Engine, stream: Ptr, destination: u32, size: u32, component: u32, unit: u32) {
    let input = e.mem.u32(stream.addr() + 0x24c);
    let function = e.mem.u32(input + 8);
    e.mem.set_u32(component, unit);
    let done = e
        .call(function, &args![input, destination, size, component, 1u32])
        .u32();
    let position = e.mem.u32(input + 4).wrapping_add(done);
    e.mem.set_u32(input + 4, position);
}

/// One write to the stream's output (`NiStream` +0x250, write function +0xc, position +4).
fn write(e: &mut Engine, stream: Ptr, source: u32, size: u32, component: u32, unit: u32) {
    let output = e.mem.u32(stream.addr() + 0x250);
    let function = e.mem.u32(output + 0xc);
    e.mem.set_u32(component, unit);
    let done = e
        .call(function, &args![output, source, size, component, 1u32])
        .u32();
    let position = e.mem.u32(output + 4).wrapping_add(done);
    e.mem.set_u32(output + 4, position);
}

// Typed from 00a8b2c0
/// `NiPalette::LoadBinary` (Xbox PDB): `NiObject::LoadBinary`, then from the stream the
/// alpha flag (one byte, stored as `!= 0`), the entry count (4 bytes; a different count
/// replaces the entry block with a new one) and the entries (count times 4 bytes, component
/// size 1); then the renderer is told.
pub fn load_binary(e: &mut Engine, this: Ptr<NiPalette>, stream: Ptr) {
    let palette = this.addr();
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    e.with_stack(0xc, |e, frame| {
        let (count, component, flag) = (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        read(e, stream, flag, 1, component, 1);
        let alpha = e.mem.u8(flag) != 0;
        e.mem.set_u8(palette + 8, u8::from(alpha));
        read(e, stream, count, 4, component, 4);
        let entries = e.mem.u32(count);
        if entries != e.mem.u32(palette + 0xc) {
            let old = e.mem.u32(palette + 0x14);
            memory_deallocate(e, old);
            e.mem.set_u32(palette + 0xc, entries);
            let block = memory_allocate(e, entry_bytes(entries));
            e.mem.set_u32(palette + 0x14, block);
        }
        let bytes = e.mem.u32(palette + 0xc).wrapping_mul(4);
        let block = e.mem.u32(palette + 0x14);
        read(e, stream, block, bytes, component, 1);
    });
    notify_renderer(e, palette);
}

// Typed from 00a8b3c0
/// `NiPalette::SaveBinary` (Xbox PDB): the empty base `00a89af0`, then to the stream the
/// alpha byte, the entry count (4 bytes) and the entries (count times 4 bytes, component
/// size 1).
pub fn save_binary(e: &mut Engine, this: Ptr<NiPalette>, stream: Ptr) {
    let palette = this.addr();
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.with_stack(8, |e, frame| {
        let (component, byte) = (frame.addr(), frame.addr() + 4);
        let alpha = e.mem.u8(palette + 8);
        e.mem.set_u8(byte, alpha);
        write(e, stream, byte, 1, component, 1);
        write(e, stream, palette + 0xc, 4, component, 4);
        let bytes = e.mem.u32(palette + 0xc).wrapping_mul(4);
        let block = e.mem.u32(palette + 0x14);
        write(e, stream, block, bytes, component, 1);
    });
}

/// `NiGetViewerString` (`00a7d330`), its `unsigned int` overload (`00a7d350`?), the
/// viewer-string array's grow (`0096ad30`) and set-at (`0096ae90`), and the parent's
/// `GetViewerStrings` (`00a5d6e0`).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const CLASS_NAME_POINTER: u32 = 0x011f_5c08;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a8b460
/// `NiPalette::GetViewerStrings` (Xbox PDB): runs the parent class's `GetViewerStrings`
/// on `strings`, then appends the class name (the first word of the `NiRTTI` record at
/// `011f5c08`, passed through `NiGetViewerString`) to the viewer-string array: when the
/// 16-bit size (`+0xA`) has reached the capacity (`+0x8`) the array is grown by the step
/// (`+0xE`) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPalette>, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a8_af40,
            is_equal(Ptr<NiPalette>, Ptr<NiPalette>) -> bool
        ),
        entry!(0x00a8_afc0, palette_list_add(Ptr<NiPalette>)),
        entry!(0x00a8_b010, palette_list_remove(Ptr<NiPalette>)),
        entry!(0x00a8_b070, get_rtti() -> Ptr),
        entry!(
            0x00a8_b080,
            copy_constructor(Ptr<NiPalette>, Ptr<NiPalette>) -> Ptr<NiPalette>
        ),
        entry!(
            0x00a8_b110,
            from_entries(Ptr<NiPalette>, u32, u32, Ptr) -> Ptr<NiPalette>
        ),
        entry!(
            0x00a8_b190,
            operator_assign(Ptr<NiPalette>, Ptr<NiPalette>) -> Ptr<NiPalette>
        ),
        entry!(0x00a8_b220, create() -> Ptr<NiPalette>),
        entry!(
            0x00a8_b270,
            scalar_deleting_destructor(Ptr<NiPalette>, u32) -> Ptr<NiPalette>
        ),
        entry!(0x00a8_b2c0, load_binary(Ptr<NiPalette>, Ptr)),
        entry!(0x00a8_b3c0, save_binary(Ptr<NiPalette>, Ptr)),
        entry!(0x00a8_b460, get_viewer_strings(Ptr<NiPalette>, Ptr)),
    ]
}
