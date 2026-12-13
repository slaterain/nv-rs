//! `bhkConstraintChain` (`bhkconstraintchain.obj`): the Cinfo's binary load and save, the
//! destructor and save, the entity registration and comparison, `Init`, `Add`, `Remove`,
//! `ProcessEntities`, `CopyCinfo`, `LinkObject` and `CopyMembers`.
//!
//! `bhkConstraintChain` is a `bhkConstraint` (vtable `010ca14c`) whose Havok constraint
//! (`+8`) is an `hkpConstraintChainInstance`: its chained entities are the `hkArray` at
//! `+0x38` (data pointer) and `+0x3c` (count). `hkConstraintChainCinfo` extends
//! `hkConstraintCinfo` (0x14 bytes: `pData` at `+4`, priority, the two entities) with the
//! `hkArray` of entities at `+0x14` (data), `+0x18` (count) and `+0x1c` (capacity in the low
//! 30 bits, flags above).
//!
//! **Threads.** Constraint chains are initialised, added, removed, processed, copied and
//! streamed on the main thread and on the Havok threads: [`Threads::Both`] as the family.
//! **Floats.** None: every value is a word.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `NiStream::ReadMultipleLinkIDs` (`00a64670`), `GetNumberOfLinkIDs` (`00a63460`) and
/// `GetObjectFromLinkID` (`00a63430`).
const READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `hkConstraintCinfo::LoadBinary` (`00c8a230`) and `SaveBinary` (`00c8a280`), family members.
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
/// `bhkConstraint` (engine map names): `SaveBinary` (`00c89920`), `RegisterStreamables`
/// (`00c898e0`), `IsEqual` (`00c896c0`), `~bhkConstraint` (`00c89640`), `CopyCinfo`
/// (`00c89c80`), `CopyMembers` (`00c89730`) and `LinkObject` (`00c89860`), family members.
const CONSTRAINT_SAVE_BINARY: u32 = 0x00c8_9920;
const CONSTRAINT_REGISTER_STREAMABLES: u32 = 0x00c8_98e0;
const CONSTRAINT_IS_EQUAL: u32 = 0x00c8_96c0;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
const CONSTRAINT_LINK_OBJECT: u32 = 0x00c8_9860;
/// `bhkSerializable::Kill` (`00c876a0`).
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
/// The Havok constraint chain instance: constructor (`00dd0530`) and `addEntity`
/// (`00dd04d0`).
const INSTANCE_CONSTRUCT: u32 = 0x00dd_0530;
const INSTANCE_ADD_ENTITY: u32 = 0x00dd_04d0;
/// Reference count decrement of a Havok object (`00c905b0`) and `hkArrayUtil::_reserve`
/// (`00c908c0`, a family member).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// The memory router (`00c85750`, a family member).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `bhkWorld::Add_ov2` (`00c6b320`) and `Remove_ov3` (`00c68d50`).
const WORLD_ADD: u32 = 0x00c6_b320;
const WORLD_REMOVE: u32 = 0x00c6_8d50;
/// A function of no effect called on a wrapper (`00a29680`).
const NO_EFFECT: u32 = 0x00a2_9680;
/// The Havok string stream: constructor (`00cc0500`), string write (`00cc01c0`) and
/// destructor (`00cc00e0`), and the error reporter object at `01268360` (virtual `+0xc`).
const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
const OSTREAM_WRITE_STRING: u32 = 0x00cc_01c0;
const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
const ERROR_REPORTER: u32 = 0x0126_8360;
/// The text (`010c5e30`) and the file name (`010d0c28`) of the report, its id and its line.
const REPORT_TEXT: u32 = 0x010c_5e30;
const REPORT_FILE: u32 = 0x010d_0c28;
const REPORT_ID: u32 = 0x234f_24fc;
const REPORT_LINE: u32 = 0x168;
/// `bhkConstraintChain::iCount` (static, `01268f80`) and the vtable (`010ca14c`).
const INSTANCE_COUNT: u32 = 0x0126_8f80;
const CONSTRAINT_CHAIN_VTABLE: u32 = 0x010c_a14c;
/// Per-thread word the functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// Size of the Havok constraint chain instance.
const INSTANCE_SIZE: u32 = 0x48;

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

/// The allocator of the memory router (`00c85750`, field `+0x10`).
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

/// Makes the `hkArray` at `array` hold `wanted` elements: when its capacity (low 30 bits of
/// `+8`) is below `wanted` (signed), reserves the larger of twice the capacity and `wanted`
/// (`hkArrayUtil::_reserve` with 4-byte elements); then stores `wanted` as the size (`+4`).
fn set_array_size(e: &mut Engine, array: u32, wanted: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if (wanted as i32) < (doubled as i32) {
            doubled
        } else {
            wanted
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            super::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity as i32,
                4
            )
        );
    }
    e.mem.set_u32(array + 4, wanted);
}

// Typed from 00d53200
/// `hkConstraintChainCinfo::LoadBinary`, `(stream)`: reads the link ids from the stream
/// (`00a64670`), then the base Cinfo load (`00c8a230`).
pub fn hk_constraint_chain_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(READ_MULTIPLE_LINK_IDS, &args![stream]);
    typed_call!(
        FAMILY,
        0x00c8_a230,
        super::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            Ptr::new(this.addr()),
            stream.addr()
        )
    );
}

// Typed from 00d53220
/// `bhkConstraintChain::~bhkConstraintChain`: stores the vtable `010ca14c`, runs
/// `bhkSerializable::Kill` (`00c876a0`), lowers the instance count (`01268f80`) and runs the
/// base destructor (`00c89640`).
pub fn bhk_constraint_chain_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CONSTRAINT_CHAIN_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(INSTANCE_COUNT).wrapping_sub(1);
    e.mem.set_u32(INSTANCE_COUNT, count);
    typed_call!(
        FAMILY,
        0x00c8_9640,
        super::bhk_constraint::bhk_constraint_destructor(e, this)
    );
}

// Typed from 00d53290
/// `bhkConstraintChain::SaveBinary`: a 5-byte jump to `bhkConstraint::SaveBinary`
/// (`00c89920`), passing on `this` and the stream.
pub fn bhk_constraint_chain_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_9920,
        super::bhk_constraint::bhk_constraint_save_binary(e, this, stream.addr())
    );
}

// Typed from 00d532a0
/// `bhkConstraintChain::RegisterStreamables`, `(stream)`: for each chained entity of the
/// Havok constraint (`+8`) the wrapper object at the entity's `+0xc` is asked to register
/// (its virtual `+0x54` with the stream); then the base registration (`00c898e0`), whose
/// result is the answer.
pub fn bhk_constraint_chain_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    let object = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let mut index = 0;
    while index < e.mem.u32(object + 0x3c) as i32 {
        let entities = e.mem.u32(object + 0x38);
        let entity = e.mem.u32(entities + 4 * index as u32);
        let wrapper = if entity != 0 {
            e.mem.u32(entity + 0xc)
        } else {
            0
        };
        e.vcall(wrapper, 0x54, &args![stream]);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c8_98e0,
        super::bhk_constraint::bhk_constraint_register_streamables(e, this, stream.addr())
    ) as u8
}

// Typed from 00d532f0
/// `bhkConstraintChain::IsEqual`, `(other)`: false when the base comparison (`00c896c0`) is;
/// otherwise true when both Havok constraints (`+8`) have the same number of chained entities
/// and the same entity pointers.
pub fn bhk_constraint_chain_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c8_96c0,
        super::bhk_constraint::bhk_constraint_is_equal(e, this, other)
    ) {
        return false;
    }
    let mine = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let theirs = if other.addr() != 0 {
        e.mem.u32(other.addr() + 8)
    } else {
        0
    };
    let count = e.mem.u32(mine + 0x3c) as i32;
    let mut equal = count == e.mem.u32(theirs + 0x3c) as i32;
    let mut index = 0;
    while equal && index < count {
        let mine_entities = e.mem.u32(mine + 0x38);
        let their_entities = e.mem.u32(theirs + 0x38);
        let offset = 4 * index as u32;
        equal = e.mem.u32(mine_entities + offset) == e.mem.u32(their_entities + offset);
        index += 1;
    }
    equal
}

// Typed from 00d53360
/// `hkConstraintChainCinfo::SaveBinary`, `(stream)`: writes the entity count (`+0x18`, 4 bytes
/// through the stream's output object, `stream + 0x250`, function pointer at `+0xc` called as
/// `(output, buffer, size, &size, 1)`, advancing the object's position at `+4`), writes the
/// link id of the wrapper (`+0xc`) of each entity (the stream's virtual `+0x30`; 0 for a null
/// entity), then the base Cinfo save (`00c8a280`).
pub fn hk_constraint_chain_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let output = e.mem.u32(stream.addr() + 0x250);
    let writer = e.mem.u32(output + 0xc);
    let count = e.mem.u32(this.addr() + 0x18);
    // The count the write takes from, and the size cell holding 4.
    e.with_stack(8, |e, cells| {
        let count_cell = cells.addr();
        let size_cell = count_cell + 4;
        e.mem.set_u32(count_cell, count);
        e.mem.set_u32(size_cell, 4);
        let written = e
            .call(writer, &args![output, count_cell, 4u32, size_cell, 1u32])
            .u32();
        let position = e.mem.u32(output + 4);
        e.mem.set_u32(output + 4, position.wrapping_add(written));
    });
    let mut index = 0u32;
    while index < count {
        let entities = e.mem.u32(this.addr() + 0x14);
        let entity = e.mem.u32(entities + 4 * index);
        let wrapper = if entity != 0 {
            e.mem.u32(entity + 0xc)
        } else {
            0
        };
        e.vcall(stream.addr(), 0x30, &args![wrapper]);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c8_a280,
        super::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            Ptr::new(this.addr()),
            stream.addr()
        )
    );
}

// Typed from 00d533e0
/// `bhkConstraintChain::Init`, `(cinfo)`: the argument is the `hkSerializableCinfo` base of
/// the Cinfo (`+4` of the `hkConstraintChainCinfo`; 0 stays 0). Inside the
/// `TLS + 0x2b4 = 0x10` scope, allocates an `hkpConstraintChainInstance` (0x48 bytes from the
/// memory router's allocator, the block's `+4` word set to 0x48), constructs it with the
/// Cinfo's `pData` (`+4`), adds each entity of the Cinfo's array (`+0x14`, count `+0x18`),
/// sets it as the Havok constraint (virtual `+0x8c`), releases the reference the construction
/// gave (`00c905b0`) and calls the virtual `+0xbc` with the argument.
pub fn bhk_constraint_chain_init(e: &mut Engine, this: Ptr, cinfo_base: Ptr) {
    let scope = enter_scope(e);
    let cinfo = if cinfo_base.addr() != 0 {
        cinfo_base.addr().wrapping_sub(4)
    } else {
        0
    };
    let data = e.mem.u32(cinfo + 4);
    let allocator = allocator(e);
    let block = e.vcall(allocator, 4, &args![INSTANCE_SIZE]).u32();
    e.mem.set_u16(block + 4, INSTANCE_SIZE as u16);
    let instance = e.call(INSTANCE_CONSTRUCT, &args![block, data]).u32();
    let mut index = 0;
    while index < e.mem.u32(cinfo + 0x18) as i32 {
        let entities = e.mem.u32(cinfo + 0x14);
        let entity = e.mem.u32(entities + 4 * index as u32);
        e.call(INSTANCE_ADD_ENTITY, &args![instance, entity]);
        index += 1;
    }
    e.vcall(this.addr(), 0x8c, &args![instance]);
    e.call(REMOVE_REFERENCE, &args![instance]);
    e.vcall(this.addr(), 0xbc, &args![cinfo_base]);
    leave_scope(e, scope);
}

// Typed from 00d534e0
/// `bhkConstraintChain::Add`, `(world)`: inside the `TLS + 0x2b4 = 0x10` scope, false when
/// there is no Havok constraint (`+8`). With a world, when the world the chain reports
/// (virtual `+0x94`) is not the one the argument reports (its virtual `+0x94`), runs virtual
/// `+0xa0`, then virtual `+0xd8` with the world and 1, adds the Havok constraint to the world
/// (`00c6b320`) and answers true. When the two worlds are the same nothing is called; with no
/// world argument only virtual `+0xa0` runs. Both answer false.
pub fn bhk_constraint_chain_add(e: &mut Engine, this: Ptr, world: Ptr) -> bool {
    let scope = enter_scope(e);
    let object = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let mut added = false;
    if object != 0 {
        if world.addr() == 0 {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let mine = e.vcall(this.addr(), 0x94, &args![]).u32();
            let theirs = e.vcall(world.addr(), 0x94, &args![]).u32();
            if mine != theirs {
                e.vcall(this.addr(), 0xa0, &args![]);
                e.vcall(this.addr(), 0xd8, &args![world, 1u32]);
                e.call(WORLD_ADD, &args![world, object]);
                added = true;
            }
        }
    }
    leave_scope(e, scope);
    added
}

// Typed from 00d535d0
/// `bhkConstraintChain::Remove`: inside the `TLS + 0x2b4 = 0x10` scope, takes the object the
/// chain's virtual `+0x94` answers and its `bhkWorld` (`+0x350`); false when there is none.
/// Otherwise removes the Havok constraint (`+8`) from it (`00c68d50`), runs the chain's
/// virtual `+0xd8` with the world and 0, and answers the removal's result.
pub fn bhk_constraint_chain_remove(e: &mut Engine, this: Ptr) -> u8 {
    let scope = enter_scope(e);
    let owner = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if owner != 0 {
        e.mem.u32(owner + 0x350)
    } else {
        0
    };
    let mut removed = 0;
    if world != 0 {
        let object = e.mem.u32(this.addr() + 8);
        removed = e.call(WORLD_REMOVE, &args![world, object]).u8();
        e.vcall(this.addr(), 0xd8, &args![world, 0u32]);
    }
    leave_scope(e, scope);
    removed
}

// Typed from 00d536a0
/// `bhkConstraintChain::ProcessEntities`, `(world, add)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, goes through the chained entities of the Havok constraint (`+8`). Answers true when
/// an entity or its wrapper (`+0xc`) is missing while adding, else false.
pub fn bhk_constraint_chain_process_entities(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    add: bool,
) -> bool {
    let scope = enter_scope(e);
    let mut missing = false;
    let object = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let mut index = 0;
    while index < e.mem.u32(object + 0x3c) as i32 {
        let entities = e.mem.u32(object + 0x38);
        let entity = e.mem.u32(entities + 4 * index as u32);
        if add {
            let wrapper = if entity != 0 {
                e.mem.u32(entity + 0xc)
            } else {
                0
            };
            if wrapper == 0 {
                missing = true;
                let owner = e.vcall(world.addr(), 0x94, &args![]).u32();
                let word = if owner != 0 {
                    e.mem.u32(owner + 0x24)
                } else {
                    0
                };
                e.vcall(this.addr(), 0xc8, &args![word]);
            } else {
                add_entity(e, this, world, entity, wrapper);
            }
        } else {
            let owner = e.vcall(world.addr(), 0x94, &args![]).u32();
            let word = if owner != 0 {
                e.mem.u32(owner + 0x24)
            } else {
                0
            };
            if entity == word {
                e.vcall(this.addr(), 0xc8, &args![0u32]);
            }
        }
        index += 1;
    }
    leave_scope(e, scope);
    missing
}

/// The adding branch of [`bhk_constraint_chain_process_entities`] for an entity with a wrapper.
fn add_entity(e: &mut Engine, this: Ptr, world: Ptr, entity: u32, wrapper: u32) {
    let havok_entity = e.mem.u32(wrapper + 8);
    let mut in_world = false;
    if havok_entity != 0 {
        e.call(NO_EFFECT, &args![wrapper]);
        in_world = e.mem.u32(havok_entity + 8) != 0;
        e.call(NO_EFFECT, &args![wrapper]);
    }
    if !in_world {
        let source = e.vcall(this.addr(), 0xcc, &args![]).u32();
        let high = e.mem.u32(source + 0x2c) & 0xffff_0000;
        let low = u32::from(e.mem.u16(entity + 0x2c));
        e.mem.set_u32(entity + 0x2c, high | low);
    }
    if e.mem.u32(world.addr() + 0x18) != 0 {
        return;
    }
    e.vcall(wrapper, 0x9c, &args![world]);
    let answer = e.vcall(wrapper, 0x94, &args![]).u32();
    if answer != 0 || e.mem.u8(wrapper + 0x10) & 0x30 != 0 {
        return;
    }
    // The hkOstream object (0xc bytes) and its 0x200-byte buffer.
    e.with_stack(0x20c, |e, frame| {
        let stream = frame.addr();
        let buffer = stream + 0xc;
        e.call(OSTREAM_CONSTRUCT, &args![stream, buffer, 0x200u32, 1u32]);
        e.call(OSTREAM_WRITE_STRING, &args![stream, REPORT_TEXT]);
        let reporter = e.mem.u32(ERROR_REPORTER);
        e.vcall(
            reporter,
            0xc,
            &args![1u32, REPORT_ID, buffer, REPORT_FILE, REPORT_LINE],
        );
        e.call(OSTREAM_DESTRUCT, &args![stream]);
    });
    e.vcall(wrapper, 0xc8, &args![world]);
}

// Typed from 00d53900
/// `bhkConstraintChain::CopyCinfo`, `(cinfo)`: the base copy (`00c89c80`), then, with a Havok
/// constraint (`+8`), makes the Cinfo's entity array (`+0x14`) as large as the constraint's
/// chained entities and copies their pointers.
pub fn bhk_constraint_chain_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_9c80,
        super::bhk_constraint::bhk_constraint_copy_cinfo(e, this, Ptr::new(cinfo.addr()))
    );
    if this.addr() == 0 {
        return;
    }
    let object = e.mem.u32(this.addr() + 8);
    if object == 0 {
        return;
    }
    let count = e.mem.u32(object + 0x3c);
    let array = cinfo.addr() + 0x14;
    set_array_size(e, array, count);
    let mut index = 0;
    while index < e.mem.u32(object + 0x3c) as i32 {
        let entities = e.mem.u32(object + 0x38);
        let entity = e.mem.u32(entities + 4 * index as u32);
        let target = e.mem.u32(array);
        e.mem.set_u32(target + 4 * index as u32, entity);
        index += 1;
    }
}

// Typed from 00d53970
/// `bhkConstraintChain::LinkObject`, `(stream)`: inside the `TLS + 0x2b4 = 0x10` scope, makes
/// the entity array of the Cinfo (the object the chain's virtual `+0xb4` answers, minus 4; its
/// array at `+0x14`) as large as the stream's link id count (`00a63460`) and fills it with the
/// Havok entity (`+8`) of the objects the stream links (`00a63430`, one per element), then the
/// base link (`00c89860`).
pub fn bhk_constraint_chain_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let scope = enter_scope(e);
    let count = e.call(GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
    // The virtual `+0xb4` takes the address of a stack word (the parameter's own slot).
    let answer = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), stream.addr());
        e.vcall(this.addr(), 0xb4, &args![cell]).u32()
    });
    let cinfo = if answer != 0 {
        answer.wrapping_sub(4)
    } else {
        0
    };
    let array = cinfo + 0x14;
    set_array_size(e, array, count);
    let mut index = 0u32;
    while index < count {
        let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        let entity = e.mem.u32(object + 8);
        let data = e.mem.u32(array);
        e.mem.set_u32(data + 4 * index, entity);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c8_9860,
        super::bhk_constraint::bhk_constraint_link_object(e, this, stream.addr())
    );
    leave_scope(e, scope);
}

// Typed from 00d53a80
/// `bhkConstraintChain::CopyMembers`, `(source, process)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, takes the Cinfo (the object the chain's virtual `+0xb4` answers, minus 4), moves the
/// wrapper (`+0xc`) of each of its entities into a temporary array and empties its entity
/// array (count 0). Then refills the Cinfo's array with the Havok entities (`+8`) of the
/// clones of those wrappers: for each, the cloning process's map (`process + 0`, virtual `+4`
/// the bucket index of the key, virtual `+8` key equality, buckets at `+8`, items
/// `(next, key, value)`) gives the clone when there is one, else the wrapper clones itself
/// (virtual `+0x48` with the process). Last the base copy (`00c89730`, with the source and the
/// process) and the temporary array's buffer is freed through the allocator (virtual `+0x10`:
/// pointer, byte size) unless it was never allocated.
pub fn bhk_constraint_chain_copy_members(e: &mut Engine, this: Ptr, source: Ptr, process: Ptr) {
    let scope = enter_scope(e);
    // The temporary `hkArray` (data, size, capacity and flags) starts empty with the "do not
    // deallocate" flag.
    e.with_stack(0xc, |e, temporary| {
        let temporary = temporary.addr();
        e.mem.set_u32(temporary, 0);
        e.mem.set_u32(temporary + 4, 0);
        e.mem.set_u32(temporary + 8, 0x8000_0000);
        // The virtual `+0xb4` takes the address of a bool the answer does not depend on.
        let answer = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
        let cinfo = if answer != 0 {
            answer.wrapping_sub(4)
        } else {
            0
        };
        let count = e.mem.u32(cinfo + 0x18);
        set_array_size(e, temporary, count);
        let mut index = 0;
        while index < e.mem.u32(cinfo + 0x18) as i32 {
            let entities = e.mem.u32(cinfo + 0x14);
            let entity = e.mem.u32(entities + 4 * index as u32);
            let wrapper = if entity != 0 {
                e.mem.u32(entity + 0xc)
            } else {
                0
            };
            let data = e.mem.u32(temporary);
            e.mem.set_u32(data + 4 * index as u32, wrapper);
            index += 1;
        }
        e.mem.set_u32(cinfo + 0x18, 0);
        let moved = e.mem.u32(temporary + 4);
        let array = cinfo + 0x14;
        set_array_size(e, array, moved);
        let mut index = 0;
        while index < e.mem.u32(temporary + 4) as i32 {
            let map = e.mem.u32(process.addr());
            let wrapper = e.mem.u32(e.mem.u32(temporary) + 4 * index as u32);
            let bucket = e.vcall(map, 4, &args![wrapper]).u32();
            let mut item = e.mem.u32(e.mem.u32(map + 8) + 4 * bucket);
            let mut clone = 0;
            while item != 0 {
                let key = e.mem.u32(item + 4);
                if e.vcall(map, 8, &args![wrapper, key]).bool() {
                    clone = e.mem.u32(item + 8);
                    break;
                }
                item = e.mem.u32(item);
            }
            if clone == 0 {
                let wrapper = e.mem.u32(e.mem.u32(temporary) + 4 * index as u32);
                clone = e.vcall(wrapper, 0x48, &args![process]).u32();
            }
            let entity = e.mem.u32(clone + 8);
            let data = e.mem.u32(array);
            e.mem.set_u32(data + 4 * index as u32, entity);
            index += 1;
        }
        typed_call!(
            FAMILY,
            0x00c8_9730,
            super::bhk_constraint::bhk_constraint_copy_members(
                e,
                this,
                source.addr(),
                process.addr()
            )
        );
        let allocator = allocator(e);
        let capacity = e.mem.u32(temporary + 8);
        e.mem.set_u32(temporary + 4, 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            let data = e.mem.u32(temporary);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
    leave_scope(e, scope);
}
