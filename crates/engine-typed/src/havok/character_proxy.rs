//! `bhkCharacterProxy` (`bhkcharacterproxy.obj`): the `ahkpCharacterProxy` constructor and
//! deleting destructor, the proxy's binary load/link/save/register, the detach and teardown,
//! `CreateClone`, `Init`, the owner release, `Link`, `CreateCinfo`, `KillCinfo` and the viewer
//! strings. (`GethkWorld` and `UnMarkWrite` are [`super::bodies::proxy_world`] and
//! [`super::bodies::un_mark_write`].)
//!
//! `bhkCharacterProxy` wraps a Havok `hkpCharacterProxy` (the PC build derives the 0xD0-byte
//! `ahkpCharacterProxy` from it, RTTI-confirmed on its vtable at `010c83e8`) and keeps the
//! `hkpCharacterProxyCinfo`-based construction info in `pInfo`. The functions that allocate,
//! construct or tear down Havok objects raise the per-thread allocation word at `TLS + 0x2b4`
//! to 0x10 for their duration and put the old value back, as `bhkWorld` does.
//!
//! **Threads.** Proxies are built, cloned and queried on the main thread and the Havok threads:
//! [`Threads::Both`] as the family. **Floats.** The up vector is moved word by word; no
//! arithmetic is done here.

use engine_core::ptr::Ptr;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// `hkMemoryRouter` lookup (`00c85750`, a family member): its `+0x10` is the allocator whose
/// slot `+4` allocates, `+8` frees `(pointer, size)` and `+0x10` frees `(pointer, bytes)`.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkpCharacterProxy`'s `m_shapePhantom` getter (`00cac980`, a family member).
const GET_SHAPE_PHANTOM: u32 = 0x00ca_c980;
/// `hkpCharacterProxy::getPosition` (`00cac910`) and `getLinearVelocity` (`00cac950`),
/// both return a pointer to a vector.
const GET_POSITION: u32 = 0x00ca_c910;
const GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
/// Sets the cinfo on the Havok proxy (`00cac9a0`, one stack argument).
const COPY_INFO_TO_PROXY: u32 = 0x00ca_c9a0;
/// `hkpCharacterProxy` base constructor (`00cada70`, takes the cinfo) and destructor
/// (`00cadb00`).
const HKP_CHARACTER_PROXY_CONSTRUCT: u32 = 0x00ca_da70;
const HKP_CHARACTER_PROXY_DESTRUCT: u32 = 0x00ca_db00;
/// `hkpEntity` / `hkpPhantom` listener removal (`00c9c670`, `00d07c10`): the listener
/// is the single stack argument.
const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
const PHANTOM_REMOVE_LISTENER: u32 = 0x00d0_7c10;
/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `bhkSerializable` base methods this unit's overrides call.
const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
const SERIALIZABLE_CLONE_LOCK: u32 = 0x00c8_76f0;
const SERIALIZABLE_CLONE_UNLOCK: u32 = 0x00c8_7700;
const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
/// `bhkRefObject::Link` (`00c87c90`).
const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
/// `NiStream` helpers: `00a645b0` (called on the stream first by `LoadBinary`) and
/// `NiStream::GetObjectFromLinkID` (`00a63430`).
const STREAM_BEFORE_LOAD: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `NiObject::RegisterStreamables` (`00a81fe0`).
const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
/// `NiGetViewerString` (`00a7d330`, cdecl) and `NiPoint3::GetViewerString` (`00a59af0`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
/// Copies a vector into a `NiPoint3` (`00458620`, cdecl `(destination, source)`).
const COPY_POINT: u32 = 0x0045_8620;
/// The viewer-string array's grow (`0096ad30`) and set-at (`0096ae90`) methods.
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `bhkCharacterProxy`'s constructor (`00c6ce80`) and the construction-info constructor
/// (`00c6cde0`), both family members.
const CHARACTER_PROXY_CONSTRUCT: u32 = 0x00c6_ce80;
const CINFO_CONSTRUCT: u32 = 0x00c6_cde0;
/// The `NiRTTI` global whose viewer string heads the proxy's list, the three name
/// strings and the default vector used when there is no Havok proxy.
const PROXY_RTTI: u32 = 0x0126_8344;
const POSITION_NAME: u32 = 0x010c_8400;
const VELOCITY_NAME: u32 = 0x010c_83fc;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
/// The Havok error/reporting object (`01268360` holds a pointer to it): slot `0x10`
/// enables or disables one message id.
const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
const HAVOK_ERROR_SLOT_SET_ENABLED: u32 = 0x10;
const HAVOK_MESSAGE_ID: u32 = 0x6cee_9071;
/// `kernel32` `InterlockedIncrement` / `InterlockedDecrement` import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `ahkpCharacterProxy` vtables (three, one per base) and its allocation size.
const PROXY_VTABLE: u32 = 0x010c_83e8;
const PROXY_ENTITY_LISTENER_VTABLE: u32 = 0x010c_83cc;
const PROXY_PHANTOM_LISTENER_VTABLE: u32 = 0x010c_83b4;
const PROXY_SIZE: u32 = 0xd0;
/// `bhkCharacterProxy`'s allocation size (`0x3e0`) and the cinfo's (`0x80`).
const CHARACTER_PROXY_SIZE: u32 = 0x3e0;
const CINFO_SIZE: u32 = 0x80;
/// The game heap's allocator (`00aa13e0`, cdecl).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
/// Float constants of the proxy's default up vector: `0.0` and `1.0`.
const ZERO: u32 = 0x0101_1d78;
const ONE: u32 = 0x0101_2068;

layout! {
    /// `bhkCharacterProxy` (Xbox PDB), 0x3E0 bytes; the fields this unit uses.
    pub struct BhkCharacterProxy: 0x3e0 {
        /// `phkObject` (Xbox PDB): the `ahkpCharacterProxy`.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB): the `bhkCharacterProxyCinfo`.
        0x0c pInfo: Ptr,
    }

    /// `ahkpCharacterProxy` (Xbox PDB), the 0xD0-byte `hkpCharacterProxy`; PC offsets
    /// as read by this unit.
    pub struct AhkpCharacterProxy: 0xd0 {
        /// First vtable word.
        0x00 vtable: u32,
        /// `m_memSizeAndFlags` (Xbox PDB): the allocation size the deleting destructor
        /// frees.
        0x04 m_memSizeAndFlags: u16,
        /// `hkpEntityListener` base vtable.
        0x08 entityListenerVtable: u32,
        /// `hkpPhantomListener` base vtable.
        0x0c phantomListenerVtable: u32,
        /// `m_shapePhantom` (Xbox PDB).
        0x30 m_shapePhantom: Ptr,
        /// `m_up` (Xbox PDB), a four-float `hkVector4`.
        0x40 m_up: [f32; 4],
        /// `m_bodies.m_data` (Xbox PDB).
        0x8c m_bodies: Ptr,
        /// `m_bodies.m_size` (Xbox PDB).
        0x90 m_bodiesSize: i32,
        /// `m_phantoms.m_data` (Xbox PDB).
        0x98 m_phantoms: Ptr,
        /// `m_phantoms.m_size` (Xbox PDB).
        0x9c m_phantomsSize: i32,
        /// `m_userData` (Xbox PDB): the owning `bhkCharacterProxy`.
        0xc0 m_userData: Ptr,
    }
}

/// Sets the allocation-scope word to 0x10 and returns its address and old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

/// The Havok allocator of the current memory router (`router + 0x10`).
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

/// `hkpCharacterProxy::m_shapePhantom` of the Havok proxy `hk_object`.
fn shape_phantom(e: &mut Engine, hk_object: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ca_c980,
        super::bodies::proxy_phantom(e, Ptr::new(hk_object))
    )
}

// Typed from 00cabec0
/// Constructor of `ahkpCharacterProxy` (Xbox PDB class, RTTI of vtable `010c83e8`
/// confirmed; the function has no PDB name): runs the `hkpCharacterProxy` base
/// constructor with the cinfo, installs the three vtables, clears the owner at `+0xC0`
/// and sets `m_up` to `(0, 0, 1, 0)` from the exe's `0.0` and `1.0`. Returns `this`.
pub fn ahkp_character_proxy_construct(
    e: &mut Engine,
    this: Ptr<AhkpCharacterProxy>,
    cinfo: Ptr,
) -> Ptr<AhkpCharacterProxy> {
    e.call(HKP_CHARACTER_PROXY_CONSTRUCT, &args![this, cinfo]);
    let zero = e.global::<f32>(ZERO);
    let one = e.global::<f32>(ONE);
    e.set(this, AhkpCharacterProxy::vtable, PROXY_VTABLE);
    e.set(
        this,
        AhkpCharacterProxy::entityListenerVtable,
        PROXY_ENTITY_LISTENER_VTABLE,
    );
    e.set(
        this,
        AhkpCharacterProxy::phantomListenerVtable,
        PROXY_PHANTOM_LISTENER_VTABLE,
    );
    e.set(this, AhkpCharacterProxy::m_userData, Ptr::NULL);
    for (lane, value) in [zero, zero, one, zero].into_iter().enumerate() {
        e.mem.set_f32(
            this.addr() + AhkpCharacterProxy::m_up.off + 4 * lane as u32,
            value,
        );
    }
    this
}

// Typed from 00cabff0
/// `bhkCharacterProxy::LoadBinary`: prepares the stream, loads the `bhkSerializable` part,
/// then gets the cinfo through virtual slot `0xB4` (`CreateCinfo`; its out flag is the stack
/// word that held the stream) and clears its `m_shapePhantom` (`+0x48`).
pub fn bhk_character_proxy_load_binary(e: &mut Engine, this: Ptr<BhkCharacterProxy>, stream: u32) {
    e.call(STREAM_BEFORE_LOAD, &args![stream]);
    e.call(SERIALIZABLE_LOAD_BINARY, &args![this, stream]);
    let info = e
        .with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), stream);
            e.vcall(this.addr(), 0xb4, &args![slot])
        })
        .u32();
    e.mem.set_u32(info + 0x48, 0);
}

// Typed from 00cac030
/// `bhkCharacterProxy::LinkObject`: looks the linked object up in the stream, gets the cinfo
/// through virtual slot `0xB4` and, when the object exists, stores its Havok object (`+8`) as
/// the cinfo's `m_shapePhantom` (`+0x48`); then the `bhkSerializable` link.
pub fn bhk_character_proxy_link_object(e: &mut Engine, this: Ptr<BhkCharacterProxy>, stream: u32) {
    let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let info = e
        .with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), stream);
            e.vcall(this.addr(), 0xb4, &args![slot])
        })
        .u32();
    if linked != 0 {
        let hk_object = e.mem.u32(linked + 8);
        e.mem.set_u32(info + 0x48, hk_object);
    }
    e.call(SERIALIZABLE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00cac070
/// `bhkCharacterProxy::RegisterStreamables` (a `bool` in the PDB): when the Havok proxy
/// exists and its shape phantom has an owner (`phantom + 0xC`), registers that owner through
/// its virtual slot `0x54`; then `NiObject::RegisterStreamables`, whose value it answers.
pub fn bhk_character_proxy_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkCharacterProxy>,
    stream: u32,
) -> u32 {
    let hk_object = e.get(this, BhkCharacterProxy::phkObject).addr();
    if hk_object != 0 {
        let phantom = shape_phantom(e, hk_object);
        if phantom != 0 {
            let owner = e.mem.u32(phantom + 0xc);
            if owner != 0 {
                e.vcall(owner, 0x54, &args![stream]);
            }
        }
    }
    e.call(NI_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00cac0b0
/// `bhkCharacterProxy::SaveBinary`: writes the shape phantom's owner (or 0) through the
/// stream's virtual slot `0x30`, then the `bhkSerializable` part.
pub fn bhk_character_proxy_save_binary(e: &mut Engine, this: Ptr<BhkCharacterProxy>, stream: u32) {
    let hk_object = e.get(this, BhkCharacterProxy::phkObject).addr();
    let mut owner = 0;
    if hk_object != 0 {
        let phantom = shape_phantom(e, hk_object);
        if phantom != 0 {
            owner = e.mem.u32(phantom + 0xc);
        }
    }
    e.vcall(stream, 0x30, &args![owner]);
    e.call(SERIALIZABLE_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00cac120
/// Scalar deleting destructor of `ahkpCharacterProxy` (first slot of its vtable): the
/// `hkpCharacterProxy` destructor, then, when bit 0 of `flags` is set, frees the block with
/// the size kept in `m_memSizeAndFlags` through the allocator's slot `8`. Returns `this`.
pub fn ahkp_character_proxy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<AhkpCharacterProxy>,
    flags: u8,
) -> Ptr<AhkpCharacterProxy> {
    e.call(HKP_CHARACTER_PROXY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        let heap = allocator(e);
        let size = e.get(this, AhkpCharacterProxy::m_memSizeAndFlags);
        e.vcall(heap, 8, &args![this, u32::from(size)]);
    }
    this
}

// Typed from 00cac150
/// Detaches the `hkpCharacterProxy` `this` from everything it listens to: removes its entity
/// listener (`this + 8`) from every body in `m_bodies` and its phantom listener
/// (`this + 0xC`) from every phantom in `m_phantoms`, then empties both arrays. The
/// allocation-scope word is 0x10 meanwhile.
pub fn fn_00cac150(e: &mut Engine, this: Ptr<AhkpCharacterProxy>) {
    let (word, saved) = enter_scope(e);
    let mut index = 0;
    while index < e.get(this, AhkpCharacterProxy::m_bodiesSize) {
        let bodies = e.get(this, AhkpCharacterProxy::m_bodies).addr();
        let body = e.mem.u32(bodies + 4 * index as u32);
        e.call(ENTITY_REMOVE_LISTENER, &args![body, this.addr() + 8]);
        index += 1;
    }
    e.set(this, AhkpCharacterProxy::m_bodiesSize, 0);
    let mut index = 0;
    while index < e.get(this, AhkpCharacterProxy::m_phantomsSize) {
        let phantoms = e.get(this, AhkpCharacterProxy::m_phantoms).addr();
        let phantom = e.mem.u32(phantoms + 4 * index as u32);
        e.call(PHANTOM_REMOVE_LISTENER, &args![phantom, this.addr() + 0xc]);
        index += 1;
    }
    e.set(this, AhkpCharacterProxy::m_phantomsSize, 0);
    e.mem.set_u32(word, saved);
}

// Typed from 00cac250
/// `bhkCharacterProxy::CreateClone`: under the clone lock, allocates a 0x3E0-byte object and
/// constructs it (`00c6ce80`; no construction when the allocation failed), then has `this`
/// copy its members into the clone (the argument is passed on) and releases the lock.
/// Returns the clone.
pub fn bhk_character_proxy_create_clone(
    e: &mut Engine,
    this: Ptr<BhkCharacterProxy>,
    cloning: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let mut clone = 0;
    e.call(SERIALIZABLE_CLONE_LOCK, &args![]);
    let block = e.call(HEAP_ALLOCATE, &args![CHARACTER_PROXY_SIZE]).u32();
    if block != 0 {
        clone = typed_call!(
            FAMILY,
            0x00c6_ce80,
            super::character_controller::fn_00c6ce80(e, Ptr::new(block))
        )
        .addr();
    }
    e.call(SERIALIZABLE_COPY_MEMBERS, &args![this, clone, cloning]);
    e.call(SERIALIZABLE_CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

/// Calls the Havok error object's `setEnabled`-style slot `0x10` for the message id the
/// proxy construction silences (`enabled` is a `hkBool`).
fn set_message_enabled(e: &mut Engine, enabled: bool) {
    let object = e.global::<u32>(HAVOK_ERROR_OBJECT);
    e.vcall(
        object,
        HAVOK_ERROR_SLOT_SET_ENABLED,
        &args![HAVOK_MESSAGE_ID, u32::from(enabled)],
    );
}

// Typed from 00cac300
/// `bhkCharacterProxy::Init`: with the Havok message `0x6cee9071` disabled around the
/// construction, allocates the 0xD0-byte `ahkpCharacterProxy` through the router's allocator,
/// constructs it from `cinfo`, hands it to the virtual slot `0x8C` (set the Havok object) of
/// `this`, drops the construction reference (`removeReference`), then calls virtual slot
/// `0xBC` with `cinfo`.
pub fn bhk_character_proxy_init(e: &mut Engine, this: Ptr<BhkCharacterProxy>, cinfo: Ptr) {
    let (word, saved) = enter_scope(e);
    set_message_enabled(e, false);
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![PROXY_SIZE]).u32();
    e.mem.set_u16(block + 4, PROXY_SIZE as u16);
    let proxy = typed_call!(
        FAMILY,
        0x00ca_bec0,
        ahkp_character_proxy_construct(e, Ptr::new(block), cinfo)
    );
    set_message_enabled(e, true);
    e.vcall(this.addr(), 0x8c, &args![proxy]);
    e.call(REMOVE_REFERENCE, &args![proxy]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cac410
/// Drops one reference of the shape phantom's owner (`phantom + 0xC`) of the Havok proxy, if
/// any: `InterlockedDecrement` on its count at `+4`, and its virtual slot `4` (the delete)
/// when the count reached zero. (No PDB name.)
pub fn fn_00cac410(e: &mut Engine, this: Ptr<BhkCharacterProxy>) {
    let (word, saved) = enter_scope(e);
    let hk_object = e.get(this, BhkCharacterProxy::phkObject).addr();
    if hk_object != 0 {
        let phantom = shape_phantom(e, hk_object);
        if phantom != 0 {
            let owner = e.mem.u32(phantom + 0xc);
            if owner != 0 && e.call(INTERLOCKED_DECREMENT, &args![owner + 4]).u32() == 0 {
                e.vcall(owner, 4, &args![]);
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cac4b0
/// `bhkCharacterProxy::Link`: when `linked` (low byte) is non-zero takes a reference on the
/// shape phantom's owner (`InterlockedIncrement` at `+4`), otherwise releases one
/// (`00cac410`); then points the Havok proxy's `m_userData` (`+0xC0`) at `this` (linked) or
/// null (unlinked) and runs `bhkRefObject::Link`.
pub fn bhk_character_proxy_link(e: &mut Engine, this: Ptr<BhkCharacterProxy>, linked: u32) {
    let hk_object = if this.is_null() {
        0
    } else {
        e.get(this, BhkCharacterProxy::phkObject).addr()
    };
    if linked as u8 != 0 {
        let held = e.get(this, BhkCharacterProxy::phkObject).addr();
        if held != 0 {
            let phantom = shape_phantom(e, held);
            if phantom != 0 {
                let owner = e.mem.u32(phantom + 0xc);
                if owner != 0 {
                    e.call(INTERLOCKED_INCREMENT, &args![owner + 4]);
                }
            }
        }
    } else {
        typed_call!(FAMILY, 0x00ca_c410, fn_00cac410(e, this));
    }
    if hk_object != 0 {
        let owner_pointer = if linked as u8 != 0 { this.addr() } else { 0 };
        e.mem.set_u32(hk_object + 0xc0, owner_pointer);
    }
    e.call(REF_OBJECT_LINK, &args![this, linked]);
}

// Typed from 00cac520
/// `bhkCharacterProxy::CreateCinfo`: writes into the byte at `created` whether `pInfo` was
/// empty; if so, allocates the 0x80-byte cinfo through the router's allocator, constructs it
/// when the allocation succeeded (`00c6cde0`; the pointer kept is the allocation), stores it in
/// `pInfo` and, when the Havok proxy exists, passes it to the proxy (`00cac9a0`). Returns
/// `pInfo`.
pub fn bhk_character_proxy_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkCharacterProxy>,
    created: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let empty = e.get(this, BhkCharacterProxy::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let heap = allocator(e);
        let info = e.vcall(heap, 4, &args![CINFO_SIZE]).u32();
        if info != 0 {
            typed_call!(
                FAMILY,
                0x00c6_cde0,
                super::character_controller::fn_00c6cde0(e, Ptr::new(info))
            );
        }
        e.set(this, BhkCharacterProxy::pInfo, Ptr::<()>::new(info));
        let hk_object = e.get(this, BhkCharacterProxy::phkObject).addr();
        if hk_object != 0 {
            e.call(COPY_INFO_TO_PROXY, &args![hk_object, info]);
        }
    }
    let info = e.get(this, BhkCharacterProxy::pInfo).addr();
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cac5e0
/// `bhkCharacterProxy::KillCinfo`: when the byte `destroy` is non-zero, frees the cinfo
/// (0x80 bytes, allocator slot `8`) if there is one and clears `pInfo`.
pub fn bhk_character_proxy_kill_cinfo(e: &mut Engine, this: Ptr<BhkCharacterProxy>, destroy: u32) {
    let (word, saved) = enter_scope(e);
    if destroy as u8 != 0 {
        let info = e.get(this, BhkCharacterProxy::pInfo).addr();
        if info != 0 {
            let heap = allocator(e);
            e.vcall(heap, 8, &args![info, CINFO_SIZE]);
        }
        e.set(this, BhkCharacterProxy::pInfo, Ptr::NULL);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cac680
/// Teardown sequence of the proxy (no PDB name): virtual slot `0x98`, then `00cac150` on the
/// Havok proxy (`+8`), slot `0x98` again, then a tail call to slot `8` of the sub-object at
/// `this + 0x10` (the `m_ignoredCollisionStartCollector`, whose vtable is its own); returns
/// that call's `EAX`.
pub fn fn_00cac680(e: &mut Engine, this: Ptr<BhkCharacterProxy>) -> u32 {
    e.vcall(this.addr(), 0x98, &args![]);
    let hk_object = e.get(this, BhkCharacterProxy::phkObject);
    typed_call!(
        FAMILY,
        0x00ca_c150,
        fn_00cac150(e, Ptr::new(hk_object.addr()))
    );
    e.vcall(this.addr(), 0x98, &args![]);
    e.vcall(this.addr() + 0x10, 8, &args![]).u32()
}

/// Appends the viewer string `text` to the array `strings` (size and capacity are 16-bit
/// fields at `+0xA` and `+8`; `+0xE` is the grow step): grows it when full, then sets the
/// element at the old size.
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00cac6b0
/// `bhkCharacterProxy::GetViewerStrings`: after the `bhkSerializable` strings, appends the
/// class's viewer string, the position and the linear velocity of the Havok proxy as
/// `NiPoint3` viewer strings (the position is the default vector `01267e30` without a Havok
/// proxy; the velocity is only refreshed with one, so without it the previous `NiPoint3`
/// value is shown again). The proxy's virtual slot `0x94` brackets each read of the Havok
/// proxy.
pub fn bhk_character_proxy_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkCharacterProxy>,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    e.call(SERIALIZABLE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(PROXY_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    e.with_stack(12, |e, point| {
        let mut source = DEFAULT_VECTOR;
        let hk_object = e.get(this, BhkCharacterProxy::phkObject).addr();
        if hk_object != 0 {
            e.vcall(this.addr(), 0x94, &args![]);
            source = e.call(GET_POSITION, &args![hk_object]).u32();
            e.vcall(this.addr(), 0x94, &args![]);
        }
        e.call(COPY_POINT, &args![point, source]);
        let text = e
            .call(NI_POINT3_GET_VIEWER_STRING, &args![point, POSITION_NAME])
            .u32();
        push_viewer_string(e, strings, text);
        let hk_object = e.get(this, BhkCharacterProxy::phkObject).addr();
        if hk_object != 0 {
            e.vcall(this.addr(), 0x94, &args![]);
            let velocity = e.call(GET_LINEAR_VELOCITY, &args![hk_object]).u32();
            e.call(COPY_POINT, &args![point, velocity]);
            e.vcall(this.addr(), 0x94, &args![]);
        }
        let text = e
            .call(NI_POINT3_GET_VIEWER_STRING, &args![point, VELOCITY_NAME])
            .u32();
        push_viewer_string(e, strings, text);
    });
    e.mem.set_u32(word, saved);
}
