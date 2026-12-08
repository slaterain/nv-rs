//! The small map/array helpers at the end of `navmesh_util`: the vertex map's bucket constructor
//! (`0069ad40`, the temporary map the topology repair builds with its immediate vtable), the
//! obstacle map's clear and copy (`006993c0`, `00699450`, `006994b0`, `00699510`: a 0x20-byte local
//! memory-DC object whose two embedded maps are constructed and destroyed around the undo array's
//! walk, and the token the array operation runs under), and the edge-handle lookups (`00698fc0`,
//! `006995c0`, `00699630`): the obstacle undo array at `NavMesh + 0xD0`, searched for the record
//! holding a form.

use super::layout::NavMesh;
use super::FAMILY;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Callees outside the family.
const MAP_BASE_CTOR: u32 = 0x0069_b360;
const MAP_CTOR: u32 = 0x0069_af30;
const MAP_DTOR: u32 = 0x0069_af60;
const TOKEN_NEW: u32 = 0x0063_3c90;
const ARRAY_OP: u32 = 0x006c_61b0;
const TOKEN_DROP: u32 = 0x0045_cec0;

/// The vertex map's vtable, an immediate address (`MOV dword ptr [ECX], 0x0106b184`).
const VERTEX_MAP_VTABLE: u32 = 0x0106_b184;
/// The obstacle undo array inside a `NavMesh`.
const UNDO_ARRAY: u32 = 0xd0;
/// The second embedded map of the 0x20-byte context.
const CONTEXT_MAP_B: u32 = 0x10;
/// The compared word inside the held form pointer (`pointer + 0xc`).
const FORM_WORD: u32 = 0x0c;
/// `00698fc0`'s no-record sentinel.
const NOT_FOUND: u32 = 0xffff_ff00;

// Typed from 0069ad40
/// The vertex map's bucket constructor (`thiscall(this, bucket_count)`): `0069b360` builds the
/// base map with `bucket_count` buckets, then the vtable is set to the immediate address `0106b184`
/// (`0069ad56`). Returns `this`.
pub fn vertex_map_new(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    e.call(MAP_BASE_CTOR, &args![this, bucket_count]);
    e.mem.set_u32(this.addr(), VERTEX_MAP_VTABLE);
    this
}

// Typed from 006993c0
/// Clears the obstacle map (`thiscall(mesh)`): one local 0x20-byte memory-DC object is constructed
/// (its two embedded maps by [`map_pair_new`]), every undo record of the array at `mesh + 0xd0` is
/// applied from newest to oldest (`00699000`), and the object is destroyed ([`map_pair_drop`]).
pub fn obstacle_map_clear(e: &mut Engine, this: Ptr<NavMesh>) {
    e.with_stack(0x20, |e, context| {
        let _: Ptr = typed_call!(FAMILY, 0x0069_9450, map_pair_new(e, context));
        let array = this.byte_add(UNDO_ARRAY);
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
        for index in (0..count).rev() {
            typed_call!(
                FAMILY,
                0x0069_9000,
                super::navmesh_util_doors::remove_undo_record(e, this, index, context)
            );
        }
        typed_call!(FAMILY, 0x0069_94b0, map_pair_drop(e, context));
    });
}

// Typed from 00699450
/// Constructs the two embedded map members of the 0x20-byte context at offsets zero and 0x10
/// (`thiscall(this)`): `0069af30` on each. Returns `this`.
pub fn map_pair_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MAP_CTOR, &args![this]);
    e.call(MAP_CTOR, &args![this.byte_add(CONTEXT_MAP_B)]);
    this
}

// Typed from 006994b0
/// Destroys the two embedded map members in reverse declaration order (`thiscall(this)`): the one
/// at `this + 0x10` first, then the one at offset zero (`0069af60` on each).
pub fn map_pair_drop(e: &mut Engine, this: Ptr) {
    // 006994dd-006994e3: ECX = this + 0x10, then 006994ef-006994f2: ECX = this.
    e.call(MAP_DTOR, &args![this.byte_add(CONTEXT_MAP_B)]);
    e.call(MAP_DTOR, &args![this]);
}

// Typed from 00699510
/// Runs the array operation under a cancellation token (`thiscall(this, operation)`): a 4-byte
/// token source on the stack (`00633c90`), `006c61b0` on the array at `this + 0xd0` and the token,
/// then the source is destroyed (`0045cec0`). Returns the operation's result.
pub fn obstacle_map_copy(e: &mut Engine, this: Ptr, operation: Ptr) -> u32 {
    e.with_stack(4, |e, token| {
        e.call(TOKEN_NEW, &args![token, operation]);
        let result = e
            .call(ARRAY_OP, &args![this.byte_add(UNDO_ARRAY), token])
            .u32();
        e.call(TOKEN_DROP, &args![token]);
        result
    })
}

// Typed from 00698fc0
/// Finds the obstacle record for `key` and applies the undo at that index
/// (`thiscall(mesh, key, context)`): [`undo_record_for_key`] into a stack out-word; when it returns
/// -1 the sentinel `0xffffff00` is returned, else `00699000` applies the undo and its result is
/// returned.
pub fn undo_apply_for_key(e: &mut Engine, this: Ptr<NavMesh>, key: Ptr, context: Ptr) -> u32 {
    let found = e.with_stack(4, |e, out| {
        typed_call!(FAMILY, 0x0069_9630, undo_record_for_key(e, this, key, out))
    });
    if found == u32::MAX {
        NOT_FOUND
    } else {
        typed_call!(
            FAMILY,
            0x0069_9000,
            super::navmesh_util_doors::remove_undo_record(e, this, found, context)
        )
    }
}

// Typed from 006995c0
/// The first obstacle undo entry of the array at `mesh + 0xd0` whose held form pointer matches
/// `form` (`thiscall(mesh, form)`): each element's word at offset zero (`00559450`) is compared at
/// `+0xc` by `004b0460`; the count (`0044ddc0`) is read before each element (006995e4). Returns the
/// index, or -1 when no entry matches.
pub fn undo_index_of_form(e: &mut Engine, this: Ptr<NavMesh>, form: Ptr) -> u32 {
    let array = this.byte_add(UNDO_ARRAY);
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element));
        if typed_call!(
            scene::FAMILY,
            0x004b_0460,
            scene::containers::pointer_equals(e, Ptr::<()>::new(pointer + FORM_WORD), form)
        ) {
            return index;
        }
        index += 1;
    }
    u32::MAX
}

// Typed from 00699630
/// Finds the obstacle record containing `key` (`thiscall(mesh, key, out_record)`):
/// [`undo_index_of_form`]; on failure writes null to `out_record` and returns -1, on success
/// writes the record pointer (the element's word at zero) to `out_record` and returns the index.
pub fn undo_record_for_key(e: &mut Engine, this: Ptr<NavMesh>, key: Ptr, out_record: Ptr) -> u32 {
    let index = typed_call!(FAMILY, 0x0069_95c0, undo_index_of_form(e, this, key));
    if index == u32::MAX {
        e.mem.set_u32(out_record.addr(), 0);
        u32::MAX
    } else {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.byte_add(UNDO_ARRAY), index)
        );
        let record = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element));
        e.mem.set_u32(out_record.addr(), record);
        index
    }
}
