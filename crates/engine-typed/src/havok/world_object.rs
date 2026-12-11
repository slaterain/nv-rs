//! `bhkWorldObject`: its destructor, equality thunk, Add, cinfo copy, member copy, link
//! object/link, the AV object property get/set, the filter word setters, the display
//! geometry's create/destroy, the binary stream functions and the viewer strings.
//! A `bhkWorldObject` keeps its Havok object at `+8`; most functions reach, through its
//! `+0x10` area, a linked object (`[[hk + 0x10] + 8]`) and a 32-bit word at `hk + 0x10 +
//! 0x1C` whose upper half and bit 14 the setters change.
//! Runs on the main and AI threads; no floats of its own.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The key used when the caller passes none (an address in `.data`, used as the key value
/// itself).
const DEFAULT_PROPERTY_KEY: u32 = 0x011f_4280;
/// `00c6d840`: thiscall on the Havok world object, (output pair, key, flag) with `RET 0xc`;
/// returns the output pair, whose first word is the value.
const GET_PROPERTY: u32 = 0x00c6_d840;
/// `hkpWorldObject::removeProperty` (`00cd2a50`, `this` = the Havok object, `(out, key)`) and
/// `addProperty` (`00cd2be0`, `(key, value, 0)`), Xbox PDB names.
const REMOVE_PROPERTY: u32 = 0x00cd_2a50;
const ADD_PROPERTY: u32 = 0x00cd_2be0;
/// The vtable `bhkSerializable` stores, its live-object counter and its destructor body
/// (`00c877b0`), which `~bhkWorldObject` runs.
const SERIALIZABLE_VTABLE: u32 = 0x0103_0394;
const SERIALIZABLE_COUNT: u32 = 0x0126_810c;
const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
/// `bhkSerializable` methods.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
/// `NiObject::IsEqual` (`00ba87d0`, a jump to `00a5d470`), `(this, other)`, and the
/// `RegisterStreamables` thunk (`00a81fe0`, a jump to `00a5d2f0`; `(this, stream)`).
const NI_OBJECT_IS_EQUAL: u32 = 0x00ba_87d0;
const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
/// `bhkWorld::Add` (`00c6b0a0`, `this` = the world, `(havok object)`).
const WORLD_ADD: u32 = 0x00c6_b0a0;
/// `bhkRefObject::Link` (`00c87c90`, `(this, flag word)`).
const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
/// `NiStream::GetObjectFromLinkID` (`00a63430`, `this` = the stream, no further argument) as
/// `LinkObject` calls it, and the dynamic-cast test `00653290` (`this` = an object, `(rtti)`,
/// answers `this` or 0).
const STREAM_GET_LINKED_OBJECT: u32 = 0x00a6_3430;
const OBJECT_CAST: u32 = 0x0065_3290;
/// The RTTI records `LinkObject` tests the object and the linked object against.
const RTTI_THIS: u32 = 0x0126_81c0;
const RTTI_LINKED_FIRST: u32 = 0x0126_82e8;
const RTTI_LINKED_SECOND: u32 = 0x0126_82dc;
/// `bhkMoppBvTreeShape::bhkMoppBvTreeShape` (`00cca4e0`, `(this, shape)`, answers `this`).
const MOPP_TREE_SHAPE_CONSTRUCT: u32 = 0x00cc_a4e0;
/// The stream call `LoadBinary` makes first (`00a645b0`, `this` = the stream, no argument).
const STREAM_PREPARE: u32 = 0x00a6_45b0;
/// `bhkStream::SwapHKArray` (`00cf0930`, cdecl `(cinfo, description, cinfo + 0xC)`).
const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
/// The display node `CreateDisplayGeometry` builds: its size, constructor (`00a5ecb0`,
/// `(this, 0)`), the string it names it with (`00a5b690`, cdecl, answers a string handle,
/// whose reference count sits 8 bytes before it), the name setter (`00a5b950`, `(this,
/// &handle)`) and the word holding the empty string's handle (`0109b220`).
const DISPLAY_NODE_SIZE: u32 = 0xac;
const DISPLAY_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const STRING_CREATE: u32 = 0x00a5_b690;
const DISPLAY_NODE_SET_NAME: u32 = 0x00a5_b950;
const DISPLAY_NODE_NAME: u32 = 0x010c_4420;
const EMPTY_STRING_HANDLE: u32 = 0x0109_b220;
/// Fills a three-float vector from a collision filter word (`00c84470`, cdecl `(word,
/// vector)`).
const FILTER_COLOR: u32 = 0x00c8_4470;
/// Appends the strings of a collision filter word (`00c849b0`, `this` = the address of the
/// word, `(strings)`).
const FILTER_VIEWER_STRINGS: u32 = 0x00c8_49b0;
/// The word `GetViewerStrings` passes to `NiGetViewerString` first, the format and name of
/// the second string.
const CLASS_NAME_POINTER: u32 = 0x0126_8110;
const LINKED_FORMAT: u32 = 0x010c_59e4;
const LINKED_NAME: u32 = 0x0105_c390;
/// `NiGetViewerString` of a word (`00a7d330`) and of text (`00a7d5e0`, `(name, text)`);
/// `sprintf_s` (`00406d00`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// `kernel32` `InterlockedIncrement` / `InterlockedDecrement` import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `operator new` from the game heap (`00aa13e0`, cdecl, size).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

/// `[[[this + 8] + 0x10] + 8]`: the object linked through the Havok object's `+0x10` area,
/// 0 when `this` or any link of the chain is 0.
fn linked_object(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let havok = e.mem.u32(this + 8);
    if havok == 0 || havok.wrapping_add(0x10) == 0 {
        return 0;
    }
    let holder = e.mem.u32(havok + 0x10);
    if holder == 0 {
        return 0;
    }
    e.mem.u32(holder + 8)
}

/// The filter word at `+0x1C` of the area at `havok + 0x10` of the Havok object at
/// `this + 8`; 0 when there is none.
fn filter_word(e: &Engine, this: u32) -> u32 {
    let havok = e.mem.u32(this + 8);
    if havok != 0 && havok.wrapping_add(0x10) != 0 {
        e.mem.u32(havok + 0x2c)
    } else {
        0
    }
}

/// Stores the filter word when the Havok object exists.
fn set_filter_word(e: &mut Engine, this: u32, value: u32) {
    let havok = e.mem.u32(this + 8);
    if havok != 0 && havok.wrapping_add(0x10) != 0 {
        e.mem.set_u32(havok + 0x2c, value);
    }
}

/// `NiPointer` release: `InterlockedDecrement(&object->m_uiRefCount)`, then `DeleteThis`
/// (virtual slot 4) when it reached 0.
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// Frees the array the cinfo at `cinfo + 0xC` owns (`LoadBinary` and `SaveBinary` both do
/// it after the byte swap): clears `+0x10`, hands the pointer and the byte size (the low 30
/// bits of the word at `+0x14`, times 8) to the current Havok allocator's slot 0x10 when
/// the sign bit of that word is clear, then clears `+0xC` and sets `+0x14` to 0x80000000.
fn free_cinfo_array(e: &mut Engine, cinfo: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(cinfo + 0x14);
    e.mem.set_u32(cinfo + 0x10, 0);
    if capacity as i32 >= 0 {
        let size = (capacity & 0x3fff_ffff).wrapping_mul(8);
        let array = e.mem.u32(cinfo + 0xc);
        e.vcall(allocator, 0x10, &args![array, size]);
    }
    e.mem.set_u32(cinfo + 0xc, 0);
    e.mem.set_u32(cinfo + 0x14, 0x8000_0000);
}

// Typed from 00c85790
/// `bhkWorldObject::~bhkWorldObject` (Xbox PDB): stores the `bhkSerializable` vtable
/// (`01030394`), runs `bhkSerializable::Kill`, decrements the live counter at `0126810c` and
/// runs the `bhkSerializable` destructor body (`00c877b0`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SERIALIZABLE_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(SERIALIZABLE_COUNT);
    e.mem.set_u32(SERIALIZABLE_COUNT, count.wrapping_sub(1));
    e.call(SERIALIZABLE_DESTRUCT, &args![this]);
}

// Typed from 00c85800
/// Unnamed: a jump to `00ba87d0` (itself a jump to `NiObject::IsEqual`, `00a5d470`) with
/// `this` and the one argument unchanged. Answers its `bool`.
pub fn is_equal(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c85810
/// `bhkWorldObject::Add` (Xbox PDB): takes `world`. Answers false when `this` has no Havok
/// object (`+8`). With no world, runs virtual slot 0xA0 of `this` and answers false. Otherwise
/// asks virtual slot 0x94 for the world the object is in; when that is the word at
/// `world + 8` answers false; else runs slot 0xA0, then `bhkWorld::Add` (`00c6b0a0`) on
/// `(world, havok object)` and answers true.
pub fn add(e: &mut Engine, this: Ptr, world: u32) -> bool {
    let havok = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if havok == 0 {
        return false;
    }
    if world == 0 {
        e.vcall(this.addr(), 0xa0, &args![]);
        return false;
    }
    let current = e.vcall(this.addr(), 0x94, &args![]).u32();
    if current == e.mem.u32(world + 8) {
        return false;
    }
    e.vcall(this.addr(), 0xa0, &args![]);
    e.call(WORLD_ADD, &args![world, havok]);
    true
}

// Typed from 00c85880
/// `bhkWorldObject::CopyCinfo` (Xbox PDB): with the allocation scope word at 0x10, copies
/// from the Havok object (`+8`, when there is one) the word at `+0x10` to `cinfo + 4` and the
/// byte at `+0x28` to `cinfo + 8`, clears `cinfo + 0x10` and stores the word at `+0x2C` of the
/// Havok object in `cinfo + 0` (0 when there is no Havok object).
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let havok = e.mem.u32(this.addr() + 8);
    if havok != 0 {
        let area = havok.wrapping_add(0x10);
        if area != 0 {
            let first = e.mem.u32(area);
            e.mem.set_u32(cinfo + 4, first);
            let flag = e.mem.u8(area.wrapping_add(0x18));
            e.mem.set_u8(cinfo + 8, flag);
        }
    }
    e.mem.set_u32(cinfo + 0x10, 0);
    let havok = e.mem.u32(this.addr() + 8);
    let area = havok.wrapping_add(0x10);
    if havok != 0 && area != 0 {
        let value = e.mem.u32(area.wrapping_add(0x1c));
        e.mem.set_u32(cinfo, value);
    } else {
        e.mem.set_u32(cinfo, 0);
    }
    leave_scope(e, saved);
}

// Typed from 00c85900
/// `bhkWorldObject::CopyMembers` (Xbox PDB), with the allocation scope word at 0x10: gets
/// the cinfo (virtual slot 0xB4, with a scratch out byte), clears its word at `+0x10`; when
/// its word at `+4` is an object whose `+8` is not 0 (call it the target) and the target's
/// virtual slot 0xD0 on `context` answers false, replaces the cinfo's `+4` with the word at
/// `+8` of what the target's slot 0x48 answers on `context` (0 when it answers 0). Clears the
/// 16-bit word at cinfo `+2` and runs `bhkSerializable::CopyMembers` (`00c87600`) on `(this,
/// clone, context)`.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, context: u32) {
    let saved = enter_scope(e);
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    e.mem.set_u32(cinfo + 0x10, 0);
    let entry = e.mem.u32(cinfo + 4);
    let target = if entry != 0 { e.mem.u32(entry + 8) } else { 0 };
    if target != 0 && !e.vcall(target, 0xd0, &args![context]).bool() {
        let converted = e.vcall(target, 0x48, &args![context]).u32();
        let value = if converted != 0 {
            e.mem.u32(converted + 8)
        } else {
            0
        };
        e.mem.set_u32(cinfo + 4, value);
    }
    e.mem.set_u16(cinfo + 2, 0);
    e.call(SERIALIZABLE_COPY_MEMBERS, &args![this, clone, context]);
    leave_scope(e, saved);
}

// Typed from 00c859e0
/// `bhkWorldObject::LinkObject` (Xbox PDB): takes the stream. Gets the linked object from the
/// stream (`00a63430`) and the cinfo (virtual slot 0xB4, scratch out byte). When there is a
/// linked object it stores its word at `+8` in the cinfo's `+4`; then, when `this` casts
/// (`00653290`) to the record at `012681c0` and the linked object casts to the record at
/// `012682e8` or `012682dc`, it builds a 0x14-byte object from the heap with `00cca4e0` on the
/// linked object and stores that object's `+8` instead (when the allocation worked). At the
/// end runs `bhkSerializable::LinkObject` (`00c87670`) on `(this, stream)`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let linked = e.call(STREAM_GET_LINKED_OBJECT, &args![stream]).u32();
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if linked != 0 {
        let shape = e.mem.u32(linked + 8);
        e.mem.set_u32(cinfo + 4, shape);
        let wrap = e.call(OBJECT_CAST, &args![this, RTTI_THIS]).u32() != 0
            && (e.call(OBJECT_CAST, &args![linked, RTTI_LINKED_FIRST]).u32() != 0
                || e.call(OBJECT_CAST, &args![linked, RTTI_LINKED_SECOND])
                    .u32()
                    != 0);
        if wrap {
            let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
            let wrapper = if block != 0 {
                e.call(MOPP_TREE_SHAPE_CONSTRUCT, &args![block, linked])
                    .u32()
            } else {
                0
            };
            if wrapper != 0 {
                let inner = e.mem.u32(wrapper + 8);
                e.mem.set_u32(cinfo + 4, inner);
            }
        }
    }
    e.call(SERIALIZABLE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00c85ac0
/// `bhkWorldObject::RegisterStreamables` (Xbox PDB; a `bool` there): takes the stream. When
/// the chain `[[[this + 8] + 0x10] + 8]` leads to an object, runs its virtual slot 0x54 on
/// the stream; then the base `NiObject::RegisterStreamables` thunk (`00a81fe0`) on `(this,
/// stream)`, whose value it answers (the exe ends on that call and leaves its `EAX`, which
/// the callers test).
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        e.vcall(linked, 0x54, &args![stream]);
    }
    e.call(NI_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00c85b00
/// Unnamed (`thiscall`, no arguments), with the allocation scope word set to 0x10: when the
/// chain `[[[this + 8] + 0x10] + 8]` leads to an object, drops one reference from the
/// count at its `+4` (`InterlockedDecrement`) and, when it reached 0, runs its virtual slot 4.
pub fn release_linked(e: &mut Engine, this: Ptr) {
    let saved = enter_scope(e);
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        release_ni_object(e, linked);
    }
    leave_scope(e, saved);
}

// Typed from 00c85ba0
/// `bhkWorldObject::Link` (Xbox PDB): takes the flag word (its low byte decides). With the
/// flag set, takes a reference on the linked object (`InterlockedIncrement` of its `+4`,
/// when the chain `[[[this + 8] + 0x10] + 8]` leads to one) and stores `this` in the Havok
/// object's `+0xC`; with it clear, runs virtual slot 0xA0, `00c85b00` and stores 0 there
/// instead. Then `bhkRefObject::Link` (`00c87c90`) on `(this, flag word)`.
pub fn link(e: &mut Engine, this: Ptr, flag: u32) {
    let owner = if flag & 0xff != 0 {
        let linked = linked_object(e, this.addr());
        if linked != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![linked + 4]);
        }
        this.addr()
    } else {
        e.vcall(this.addr(), 0xa0, &args![]);
        release_linked(e, this);
        0
    };
    if !this.is_null() {
        let havok = e.mem.u32(this.addr() + 8);
        if havok != 0 {
            e.mem.set_u32(havok + 0xc, owner);
        }
    }
    e.call(REF_OBJECT_LINK, &args![this, flag]);
}

// Typed from 00c85c10
/// `bhkWorldObject::SetAVObject` (map name): takes `(object, key)`. The key is
/// `011f4280` when 0. When the Havok object (`+8`) has a property with that key in its table
/// (array at `+0x78`, count at `+0x7C`, 0x10 bytes each, the key first), removes it
/// (`hkpWorldObject::removeProperty`, `00cd2a50`, `(out pair, key)`). Then, when `object` is
/// not 0 and there is a Havok object, adds the property (`00cd2be0`, `(key, object, 0)`).
pub fn set_av_object(e: &mut Engine, this: Ptr, object: u32, key: u32) {
    let key = if key == 0 { DEFAULT_PROPERTY_KEY } else { key };
    let havok = e.mem.u32(this.addr() + 8);
    if havok != 0 {
        let count = e.mem.i32(havok + 0x7c);
        let table = e.mem.u32(havok + 0x78);
        let found = count > 0 && (0..count as u32).any(|i| e.mem.u32(table + 0x10 * i) == key);
        if found {
            e.with_stack(8, |e, out| {
                e.call(REMOVE_PROPERTY, &args![havok, out, key]);
            });
        }
    }
    if object != 0 {
        let havok = e.mem.u32(this.addr() + 8);
        if havok != 0 {
            e.call(ADD_PROPERTY, &args![havok, key, object, 0u32]);
        }
    }
}

// Typed from 00c85c80
/// `bhkWorldObject::GetAVObject` (map name). Thiscall, one word (`RET 4`).
/// Looks `key` (the address `011f4280` when null) up in the property table
/// of the Havok world object at `this + 8` (array at `+0x78`, count at
/// `+0x7c`, 0x10 bytes each, the key in the first word); when found, asks
/// `00c6d840` for the property and returns its first word, otherwise 0.
pub fn get_av_object(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let key = if key == 0 { DEFAULT_PROPERTY_KEY } else { key };
    let world_object = e.mem.u32(this.addr() + 8);
    if world_object == 0 {
        return 0;
    }
    let count = e.mem.i32(world_object + 0x7c);
    if count <= 0 {
        return 0;
    }
    let table = e.mem.u32(world_object + 0x78);
    let found = (0..count as u32).any(|i| e.mem.u32(table + 0x10 * i) == key);
    if !found {
        return 0;
    }
    e.with_stack(8, |e, out| {
        let property = e
            .call(GET_PROPERTY, &args![world_object, out, key, 0u32])
            .u32();
        e.mem.u32(property)
    })
}

// Typed from 00c85ce0
/// Unnamed (`thiscall`, one word): replaces the upper 16 bits of the filter word (the word at
/// `+0x1C` of the area at `+0x10` of the Havok object at `+8`; 0 when there is no Havok object)
/// by the low 16 bits of the argument, stores it back when there is a Havok object, then runs
/// virtual slot 0xC4 of `this`.
pub fn set_filter_group(e: &mut Engine, this: Ptr, group: u32) {
    let current = filter_word(e, this.addr());
    let value = (current & 0xffff) | (group << 16);
    set_filter_word(e, this.addr(), value);
    e.vcall(this.addr(), 0xc4, &args![]);
}

// Typed from 00c85d20
/// Unnamed (`thiscall`, one word whose low byte is the flag): sets bit 14 of the filter word
/// (see [`set_filter_group`]) when the byte is 0 and clears it otherwise, stores the word back
/// when there is a Havok object, then runs virtual slot 0xC4 of `this`.
pub fn set_filter_flag(e: &mut Engine, this: Ptr, flag: u32) {
    let current = filter_word(e, this.addr());
    let value = if flag & 0xff == 0 {
        current | 0x4000
    } else {
        current & 0xffff_bfff
    };
    set_filter_word(e, this.addr(), value);
    e.vcall(this.addr(), 0xc4, &args![]);
}

// Typed from 00c85d70
/// `bhkWorldObject::CreateDisplayGeometry` (Xbox PDB): takes `node`. When the chain
/// `[[[this + 8] + 0x10] + 8]` leads to an object (the target), uses `node` or, when it is 0,
/// builds a 0xAC-byte one from the heap (`00a5ecb0` on `(block, 0)`). A node whose `+8` is 0
/// gets its name: the string `010c4420` through `00a5b690`, set with `00a5b950` on `(node,
/// &handle)`, the handle's reference count (8 bytes before it) then dropped by
/// `InterlockedDecrement` unless it is the empty string's handle (`0109b220`). Then fills a
/// zeroed three-float vector from the filter word (`00c84470`, `(word, vector)`), runs the
/// target's virtual slot 0xD4 on `(node, vector)` and answers the node. Without a target it
/// answers `node` unchanged.
pub fn create_display_geometry(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    let target = linked_object(e, this.addr());
    if target == 0 {
        return node;
    }
    let node = if node == 0 {
        let block = e.call(HEAP_ALLOCATE, &args![DISPLAY_NODE_SIZE]).u32();
        if block != 0 {
            e.call(DISPLAY_NODE_CONSTRUCT, &args![block, 0u32]).u32()
        } else {
            block
        }
    } else {
        node
    };
    if e.mem.u32(node + 8) == 0 {
        let handle = e.call(STRING_CREATE, &args![DISPLAY_NODE_NAME]).u32();
        let handle = e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), handle);
            e.call(DISPLAY_NODE_SET_NAME, &args![node, cell]);
            e.mem.u32(cell.addr())
        });
        if handle != e.mem.u32(EMPTY_STRING_HANDLE) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    }
    e.with_stack(12, |e, vector| {
        let word = filter_word(e, this.addr());
        e.call(FILTER_COLOR, &args![word, vector]);
        e.vcall(target, 0xd4, &args![node, vector]);
    });
    node
}

// Typed from 00c85ec0
/// `bhkWorldObject::DestroyDisplayGeometry` (Xbox PDB): when the chain
/// `[[[this + 8] + 0x10] + 8]` leads to an object, jumps to its virtual slot 0xD8 (no
/// arguments); otherwise nothing.
pub fn destroy_display_geometry(e: &mut Engine, this: Ptr) {
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        e.vcall(linked, 0xd8, &args![]);
    }
}

// Typed from 00c85f20
/// `bhkWorldObject::LoadBinary` (Xbox PDB), with the allocation scope word at 0x10: runs
/// `00a645b0` on the stream, `bhkSerializable::LoadBinary` (`00c87650`) on `(this, stream)`,
/// gets the cinfo (virtual slot 0xB4, scratch out byte); when the stream's byte at `+0x1E5` is
/// not 1 swaps the cinfo's array (`bhkStream::SwapHKArray`, `00cf0930`, cdecl `(cinfo,
/// virtual slot 0xA8's answer, cinfo + 0xC)`). Frees the cinfo's array (`free_cinfo_array`),
/// byte-swaps the cinfo's first word when the byte is not 1, and, for a stream whose word at
/// `+4` is below 9, turns bit 5 of that first word into bit 15. When the word's low seven bits
/// are 8 or 0x1D, clears its bit 14.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let saved = enter_scope(e);
    e.call(STREAM_PREPARE, &args![stream]);
    e.call(SERIALIZABLE_LOAD_BINARY, &args![this, stream]);
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    let native_order = e.mem.u8(stream.addr() + 0x1e5) == 1;
    if !native_order {
        let description = e.vcall(this.addr(), 0xa8, &args![]).u32();
        e.call(SWAP_HK_ARRAY, &args![cinfo, description, cinfo + 0xc]);
    }
    free_cinfo_array(e, cinfo);
    if !native_order {
        let first = e.mem.u32(cinfo);
        e.mem.set_u32(cinfo, first.swap_bytes());
    }
    if e.mem.u32(stream.addr() + 4) < 9 {
        let first = e.mem.u32(cinfo);
        if first & 0x20 != 0 {
            e.mem.set_u32(cinfo, (first & 0xffff_ffdf) | 0x8000);
        }
    }
    let first = e.mem.u32(cinfo);
    if matches!(first & 0x7f, 8 | 0x1d) {
        e.mem.set_u32(cinfo, first & 0xffff_bfff);
    }
    leave_scope(e, saved);
}

// Typed from 00c86060
/// `bhkWorldObject::SaveBinary` (Xbox PDB), with the allocation scope word at 0x10: gets the
/// cinfo (virtual slot 0xB4, out byte); when the stream's byte at `+0x1E4` is not 1, swaps
/// the cinfo's array (`00cf0930`, as `LoadBinary`) and byte-swaps its first word. Frees the
/// cinfo's array, then takes the word at `+8` of the object at cinfo `+4` (0 when that is 0) and
/// gives it to the stream's virtual slot 0x30; runs `bhkSerializable::SaveBinary`
/// (`00c87850`) on `(this, stream)` and finally virtual slot 0xA4 of `this` with the stack
/// word that held the created flag.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let saved = enter_scope(e);
    e.with_stack(4, |e, flag| {
        let cinfo = e.vcall(this.addr(), 0xb4, &args![flag]).u32();
        let created = u32::from(e.mem.u8(flag.addr()));
        if e.mem.u8(stream.addr() + 0x1e4) != 1 {
            let description = e.vcall(this.addr(), 0xa8, &args![]).u32();
            e.call(SWAP_HK_ARRAY, &args![cinfo, description, cinfo + 0xc]);
            let first = e.mem.u32(cinfo);
            e.mem.set_u32(cinfo, first.swap_bytes());
        }
        free_cinfo_array(e, cinfo);
        let object = e.mem.u32(cinfo + 4);
        let value = if object != 0 {
            e.mem.u32(object + 8)
        } else {
            0
        };
        e.vcall(stream.addr(), 0x30, &args![value]);
        e.call(SERIALIZABLE_SAVE_BINARY, &args![this, stream]);
        e.vcall(this.addr(), 0xa4, &args![created]);
    });
    leave_scope(e, saved);
}

// Typed from 00c86190
/// `bhkWorldObject::GetViewerStrings` (Xbox PDB), with the allocation scope word at 0x10: runs
/// `bhkSerializable::GetViewerStrings` (`00c878c0`) on `(this, strings)`, appends the string
/// `NiGetViewerString` makes of the word at `01268110`, then the filter strings (`00c849b0`,
/// `this` = the address of a local holding the filter word, `(strings)`). When the chain
/// `[[[this + 8] + 0x10] + 8]` leads to an object it formats `"<name> %p"`-style text with
/// `00406d00` into a 0x80-byte buffer (format `010c59e4`, the first word of what the object's
/// virtual slot 8 answers, the object) and appends `NiGetViewerString` of it with the name
/// `0105c390` (`00a7d5e0`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let saved = enter_scope(e);
    e.call(SERIALIZABLE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    add_viewer_string(e, strings, text);
    let filter = filter_word(e, this.addr());
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), filter);
        e.call(FILTER_VIEWER_STRINGS, &args![cell, strings]);
    });
    let linked = linked_object(e, this.addr());
    if linked != 0 {
        let rtti = e.vcall(linked, 8, &args![]).u32();
        let name = e.mem.u32(rtti);
        e.with_stack(0x80, |e, buffer| {
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x80u32, LINKED_FORMAT, name, linked],
            );
            let text = e
                .call(NI_GET_VIEWER_STRING_TEXT, &args![LINKED_NAME, buffer])
                .u32();
            add_viewer_string(e, strings, text);
        });
    }
    leave_scope(e, saved);
}
