//! `bhkCharacterPointCollector` (`bhkcharacterpointcollector.obj`), the `hkpAllCdPointCollector`
//! a character controller casts with: the hit filter, the reset, the contact bookkeeping of
//! `handleCollisions`, the constructor and destructor, `addCdPoint` and the deleting destructor.
//!
//! Besides the base class's hits (`m_hits`, an `hkInplaceArray<hkpRootCdPoint, 8>`: data +0x10,
//! size +0x14, capacity and flags +0x18, storage +0x20) it remembers the objects it touched
//! (+0x3A4), a state per object (+0x3B0: 0 new, 1 seen last time, 2 seen again) and a root point
//! per object (+0x3BC), and tells the touched object's listener when a contact starts or ends.
//!
//! **Threads.** The collector is filled on the Havok threads and handled on the thread that owns
//! the world: [`Threads::Both`] as the family. **Floats.** SSE code computes lane by lane in
//! `f32` (dot products summed as `z + (y + x)`); `RSQRTSS` is the host CPU's estimate
//! ([`engine_core::x87::rsqrt_estimate`]); a float copied through `FLD`/`FSTP` goes through
//! [`engine_core::x87::x87_quiet`].

use engine_core::ptr::Ptr;
use engine_core::x87::{rsqrt_estimate, x87_quiet};
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

layout! {
    /// `bhkCharacterPointCollector` (Xbox PDB), 0x3C8 bytes.
    pub struct BhkCharacterPointCollector: 0x3C8 {
        /// `hkpCdPointCollector::m_earlyOutDistance` (Xbox PDB).
        0x004 m_earlyOutDistance: f32,
        /// `m_hits` data (Xbox PDB `hkpAllCdPointCollector::m_hits`).
        0x010 m_hits: u32,
        /// `m_hits` size.
        0x014 m_hitsSize: i32,
        /// `pStartCollector` (Xbox PDB): another collector whose points remove this one's.
        0x3A0 pStartCollector: Ptr<BhkCharacterPointCollector>,
        /// `m_collidingObjects` (Xbox PDB): `hkArray<hkpWorldObject*>`.
        0x3A4 m_collidingObjects: u32,
        /// `m_collisionStates` (Xbox PDB): `hkArray` of states.
        0x3B0 m_collisionStates: u32,
        /// `m_collisionPoints` (Xbox PDB): `hkArray<hkpRootCdPoint>`.
        0x3BC m_collisionPoints: u32,
    }
}

const POINT_SIZE: u32 = 0x70;
const HITS: u32 = 0x10;
const OBJECTS: u32 = 0x3a4;
const STATES: u32 = 0x3b0;
const POINTS: u32 = 0x3bc;

/// `bhkCharacterPointCollector`'s vtable and the base `hkpAllCdPointCollector`'s.
const VTABLE: u32 = 0x010c_b300;
const BASE_VTABLE: u32 = 0x0104_da28;
/// The reset early-out distance (`float`, `0x7F7FFFEE`).
const EARLY_OUT: u32 = 0x0104_da48;
/// A `double` constant `addCdPoint` hands to `00ec9f70`.
const SLOPE_CONSTANT: u32 = 0x010c_b310;
/// The four-lane sign mask (`0x80000000`).
const SIGN_MASK: u32 = 0x010c_44d0;
/// `0.0`, `3.0` and `0.5` (`float`): the `RSQRTSS` refinement.
const ZERO: u32 = 0x0101_1d78;
const THREE: u32 = 0x0101_7718;
const HALF: u32 = 0x0101_6248;
/// The per-thread word the Havok code sets to 0x10 for its duration.
const SCOPE_WORD: u32 = 0x2b4;

/// The memory router (`00c85750`); its +0x10 is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkArrayUtil` growth routine (cdecl `(allocator, array, size)`).
const RESERVE_MORE: u32 = 0x00c9_0940;
/// `hkReferencedObject` routines called on an object when it is added to (`00c90510`) and
/// removed from (`00c905b0`) the touched objects.
const REFERENCE_ADD: u32 = 0x00c9_0510;
const REFERENCE_REMOVE: u32 = 0x00c9_05b0;
/// `hkVector4::setRotatedDir` (Xbox PDB): `this = rotation * vector`.
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
/// `hkpAllCdPointCollector::~hkpAllCdPointCollector` (Xbox PDB).
const ALL_COLLECTOR_DESTRUCT: u32 = 0x0062_11b0;
/// A CRT routine (`LIBCMT`, unnamed in the map): argument and result in ST0 (the argument is a
/// leading `f64`).
const CRT_COSINE: u32 = 0x00ec_9f70;

fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// `(a - b) . normal` over four lanes, summed `z + (y + x)` (`SUBPS`, `MULPS`, `ADDSS`).
fn facing(a: [f32; 4], b: [f32; 4], normal: [f32; 4]) -> f32 {
    let product = [0, 1, 2, 3].map(|i| (a[i] - b[i]) * normal[i]);
    product[2] + (product[1] + product[0])
}

fn dot(a: [f32; 4], b: [f32; 4]) -> f32 {
    let product = [0, 1, 2, 3].map(|i| a[i] * b[i]);
    product[2] + (product[1] + product[0])
}

/// The root of an `hkpCdBody` (parents at +0x0C until null).
fn root(e: &Engine, mut body: u32) -> u32 {
    loop {
        let parent = e.mem.u32(body + 0xc);
        if parent == 0 {
            return body;
        }
        body = parent;
    }
}

/// The memory router's allocator (`*(00c85750() + 0x10)`).
fn allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &[]).u32();
    e.mem.u32(router + 0x10)
}

/// Grows the `hkArray` at `array` when it is full (the router is asked first either way).
fn reserve(e: &mut Engine, array: u32, element: u32) {
    let router = e.call(MEMORY_ROUTER, &[]).u32();
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        e.call(RESERVE_MORE, &args![allocator, array, element]);
    }
}

/// Removes element `index` of a 0x70-byte `hkArray` by moving the last one into its place.
fn remove_point(e: &mut Engine, array: u32, index: u32) {
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    if size != index {
        let data = e.mem.u32(array);
        copy_words(e, data + size * POINT_SIZE, data + index * POINT_SIZE, 28);
    }
}

/// Removes element `index` of a word `hkArray` the same way.
fn remove_word(e: &mut Engine, array: u32, index: u32) {
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    if size != index {
        let data = e.mem.u32(array);
        let last = e.mem.u32(data + 4 * size);
        e.mem.set_u32(data + 4 * index, last);
    }
}

/// Empties an `hkArray` and frees its storage if it owns it.
fn clear_array(e: &mut Engine, array: u32, element: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

// Typed from 00cd3080
/// Drops hits that lie behind another: going down from the last hit `i` (to 1), it compares it
/// with the hits `i - 2` down to 0 (the hit just before `i` is not compared) and removes `i`
/// (last hit moved into its place) at the first `j` whose state (+0x24) is 1 while `i`'s is not
/// and `0 < (j.position - i.position) . j.normal`. Then, with a `pStartCollector` that has
/// hits, every one of its hits `a` (last to first) removes each of this collector's hits `b`
/// (last to first) under the same test with `a` in `j`'s place. The thread's scope word
/// (+0x2B4) is 0x10 for the duration.
pub fn fn_00cd3080(e: &mut Engine, this: Ptr<BhkCharacterPointCollector>) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + SCOPE_WORD);
    e.mem.set_u32(tls + SCOPE_WORD, 0x10);
    let t = this.addr();
    let hits = t + HITS;

    let mut i = e.mem.i32(hits + 4).wrapping_sub(1);
    while i > 0 {
        if i != 1 {
            let data = e.mem.u32(hits);
            let later = data + i as u32 * POINT_SIZE;
            let mut j = i - 1;
            loop {
                j -= 1;
                let earlier = data + j as u32 * POINT_SIZE;
                if e.mem.u32(earlier + 0x24) == 1
                    && e.mem.u32(later + 0x24) != 1
                    && 0.0 < facing(lanes(e, earlier), lanes(e, later), lanes(e, earlier + 0x10))
                {
                    remove_point(e, hits, i as u32);
                    break;
                }
                if j == 0 {
                    break;
                }
            }
        }
        i -= 1;
    }

    let start = e.get(this, BhkCharacterPointCollector::pStartCollector);
    if !start.is_null() {
        let mut a = e.mem.u32(start.addr() + 0x14);
        while a != 0 {
            a -= 1;
            let mut b = e.mem.u32(hits + 4);
            while b != 0 {
                b -= 1;
                let theirs = e.mem.u32(start.addr() + 0x10) + a * POINT_SIZE;
                let ours = e.mem.u32(hits) + b * POINT_SIZE;
                if e.mem.u32(theirs + 0x24) == 1
                    && e.mem.u32(ours + 0x24) != 1
                    && 0.0 < facing(lanes(e, theirs), lanes(e, ours), lanes(e, theirs + 0x10))
                {
                    remove_point(e, hits, b);
                }
            }
        }
    }
    e.mem.set_u32(tls + SCOPE_WORD, saved);
}

// Typed from 00cd3290
/// `bhkCharacterPointCollector::reset` (Xbox PDB): empties the hits and sets the early-out
/// distance back (`0104da48`).
pub fn bhk_character_point_collector_reset(e: &mut Engine, this: Ptr<BhkCharacterPointCollector>) {
    let distance = x87_quiet(e.global::<f32>(EARLY_OUT));
    e.set(this, BhkCharacterPointCollector::m_hitsSize, 0);
    e.set(
        this,
        BhkCharacterPointCollector::m_earlyOutDistance,
        distance,
    );
}

// Typed from 00cd32b0
/// `bhkCharacterPointCollector::handleCollisions` (Xbox PDB): resets the hits, then tells each
/// touched object's listener about its contact: for an object whose word +0x2C has 0x0E or
/// 0x10 in its low 7 bits, whose point's root collidable B has an owner (its +0x08) with an
/// object at +0x350 that has a listener at +0x20, the listener's slot 0x1C (state 0, new) or
/// 0x20 (state 1, gone) gets the point. Then, last to first, an object still in state 1 is
/// released (`00c905b0`) and removed with its point and state (last element moved into its
/// place); any other state becomes 1.
pub fn bhk_character_point_collector_handle_collisions(
    e: &mut Engine,
    this: Ptr<BhkCharacterPointCollector>,
) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00cd_3290,
        bhk_character_point_collector_reset(e, this)
    );
    let mut k = 0i32;
    while k < e.mem.i32(t + STATES + 4) {
        let index = k as u32;
        let object = e.mem.u32(e.mem.u32(t + OBJECTS) + 4 * index);
        let point = e.mem.u32(t + POINTS) + index * POINT_SIZE;
        let kind = e.mem.u32(object + 0x2c) & 0x7f;
        let collidable = e.mem.u32(point + 0x48);
        let offset = e.mem.i8(collidable + 0x10) as i32 as u32;
        let owner_at = offset.wrapping_add(collidable);
        let owner = if owner_at == 0 {
            0
        } else {
            e.mem.u32(owner_at + 8)
        };
        if owner != 0 {
            let holder = e.mem.u32(owner + 0x350);
            if holder != 0 && (kind == 0x0e || kind == 0x10) {
                let listener = e.mem.u32(holder + 0x20);
                if listener != 0 {
                    let state = e.mem.u32(e.mem.u32(t + STATES) + 4 * index);
                    if state == 0 {
                        e.vcall(listener, 0x1c, &args![point]);
                    } else if state == 1 {
                        e.vcall(listener, 0x20, &args![point]);
                    }
                }
            }
        }
        k += 1;
    }

    let mut k = e.mem.i32(t + STATES + 4).wrapping_sub(1);
    while k >= 0 {
        let index = k as u32;
        let state_at = e.mem.u32(t + STATES) + 4 * index;
        if e.mem.u32(state_at) == 1 {
            let object = e.mem.u32(e.mem.u32(t + OBJECTS) + 4 * index);
            e.call(REFERENCE_REMOVE, &args![object]);
            remove_word(e, t + OBJECTS, index);
            remove_point(e, t + POINTS, index);
            remove_word(e, t + STATES, index);
        } else {
            e.mem.set_u32(state_at, 1);
        }
        k -= 1;
    }
}

// Typed from 00cd3410
/// `bhkCharacterPointCollector::bhkCharacterPointCollector` (Xbox PDB): the base collector
/// (in-place storage of 8 hits at +0x20, early-out distance `0104da48`), `pStartCollector` =
/// `start`, the three arrays empty. Returns `this`.
pub fn bhk_character_point_collector_ctor(
    e: &mut Engine,
    this: Ptr<BhkCharacterPointCollector>,
    start: Ptr<BhkCharacterPointCollector>,
) -> Ptr<BhkCharacterPointCollector> {
    let t = this.addr();
    let distance = x87_quiet(e.global::<f32>(EARLY_OUT));
    e.set(
        this,
        BhkCharacterPointCollector::m_earlyOutDistance,
        distance,
    );
    e.mem.set_u32(t, BASE_VTABLE);
    e.mem.set_u32(t + 0x18, 0x8000_0008);
    e.mem.set_u32(t + HITS, t + 0x20);
    e.set(this, BhkCharacterPointCollector::pStartCollector, start);
    e.mem.set_u32(t, VTABLE);
    for array in [OBJECTS, STATES, POINTS] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, 0x8000_0000);
    }
    e.set(this, BhkCharacterPointCollector::m_hitsSize, 0);
    this
}

// Typed from 00cd3490
/// `bhkCharacterPointCollector::~bhkCharacterPointCollector` (Xbox PDB): releases every touched
/// object (`00c905b0`), empties and frees the objects, points and states arrays (then the
/// points, states and objects again, as the inlined member destructors do), and runs the base
/// destructor. The exe's `FS:[0]` exception frame (its unwind states clear the arrays) is not
/// modeled.
pub fn bhk_character_point_collector_dtor(e: &mut Engine, this: Ptr<BhkCharacterPointCollector>) {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    let mut i = 0i32;
    while i < e.mem.i32(t + OBJECTS + 4) {
        let object = e.mem.u32(e.mem.u32(t + OBJECTS) + 4 * i as u32);
        e.call(REFERENCE_REMOVE, &args![object]);
        i += 1;
    }
    clear_array(e, t + OBJECTS, 4);
    clear_array(e, t + POINTS, POINT_SIZE);
    clear_array(e, t + STATES, 4);
    clear_array(e, t + POINTS, POINT_SIZE);
    clear_array(e, t + STATES, 4);
    clear_array(e, t + OBJECTS, 4);
    e.call(ALL_COLLECTOR_DESTRUCT, &args![this]);
}

// Typed from 00cd36a0
/// `bhkCharacterPointCollector::addCdPoint` (Xbox PDB): records the object of body B (the
/// owner of its root collidable) and keeps the contact.
///
/// A known object in state 1 goes to state 2. A new one is added (`00c90510` on it) with its
/// root point (contact, root collidables and shape keys of A and B) and state 0. Then, if the
/// object's byte +0x28 is 1 or its word +0x2C has 0x1E in the low 7 bits, the contact is
/// appended to the hits with state 0 (+0x24); when body B's shape has type 3 (its word +0x0C)
/// the state becomes 2, or 1 when the triangle's normal has a dot product with the contact
/// normal above `00ec9f70(010cb310)`; then the hits are filtered (`00cd3080`). The exe's /GS
/// cookie check is not modeled, and the 16 uninitialized stack words it copies into a new root
/// point's `m_shapeKeysA/B` (+0x28, +0x50) are zeros here.
pub fn bhk_character_point_collector_add_cd_point(
    e: &mut Engine,
    this: Ptr<BhkCharacterPointCollector>,
    event: u32,
) {
    let t = this.addr();
    let body_b = e.mem.u32(event + 0x24);
    let root_b = root(e, body_b);
    let offset = e.mem.i8(root_b + 0x10) as i32 as u32;
    let object = offset.wrapping_add(root_b);
    if object == 0 {
        return;
    }

    let count = e.mem.i32(t + OBJECTS + 4);
    let data = e.mem.u32(t + OBJECTS);
    let known = (0..count.max(0) as u32).find(|&i| e.mem.u32(data + 4 * i) == object);
    if let Some(index) = known {
        let state = e.mem.u32(t + STATES) + 4 * index;
        if e.mem.u32(state) == 1 {
            e.mem.set_u32(state, 2);
        }
    } else {
        e.call(REFERENCE_ADD, &args![object]);
        reserve(e, t + OBJECTS, 4);
        let size = e.mem.u32(t + OBJECTS + 4);
        let data = e.mem.u32(t + OBJECTS);
        e.mem.set_u32(data + 4 * size, object);
        e.mem.set_u32(t + OBJECTS + 4, size.wrapping_add(1));

        // The contact is copied to the stack before the array grows.
        let contact = [0u32, 1, 2, 3, 4, 5, 6, 7].map(|i| e.mem.u32(event + 4 * i));
        let body_a = e.mem.u32(event + 0x20);
        let root_a = root(e, body_a);
        let key_a = e.mem.u32(body_a + 4);
        let body_b = e.mem.u32(event + 0x24);
        let root_b = root(e, body_b);
        let key_b = e.mem.u32(body_b + 4);
        reserve(e, t + POINTS, POINT_SIZE);
        let size = e.mem.u32(t + POINTS + 4);
        let point = (size.wrapping_mul(POINT_SIZE)).wrapping_add(e.mem.u32(t + POINTS));
        if point != 0 {
            for (i, word) in (0u32..).zip(contact) {
                e.mem.set_u32(point + 4 * i, word);
            }
            e.mem.set_u32(point + 0x20, root_a);
            e.mem.set_u32(point + 0x24, key_a);
            e.with_stack(0x40, |e, keys| {
                copy_words(e, keys.addr(), point + 0x28, 8);
                e.mem.set_u32(point + 0x48, root_b);
                e.mem.set_u32(point + 0x4c, key_b);
                copy_words(e, keys.addr() + 0x20, point + 0x50, 8);
            });
        }
        let size = e.mem.u32(t + POINTS + 4);
        e.mem.set_u32(t + POINTS + 4, size.wrapping_add(1));

        reserve(e, t + STATES, 4);
        let size = e.mem.u32(t + STATES + 4);
        let state = e.mem.u32(t + STATES).wrapping_add(4 * size);
        if state != 0 {
            e.mem.set_u32(state, 0);
        }
        e.mem.set_u32(t + STATES + 4, size.wrapping_add(1));
    }

    if e.mem.u8(object + 0x28) != 1 && e.mem.u32(object + 0x2c) & 0x7f != 0x1e {
        return;
    }
    reserve(e, t + HITS, POINT_SIZE);
    let size = e.mem.u32(t + HITS + 4);
    let hit = size
        .wrapping_mul(POINT_SIZE)
        .wrapping_add(e.mem.u32(t + HITS));
    e.mem.set_u32(t + HITS + 4, size.wrapping_add(1));
    copy_words(e, event, hit, 8);
    let root_a = root(e, e.mem.u32(event + 0x20));
    e.mem.set_u32(hit + 0x20, root_a);
    let body_b = e.mem.u32(event + 0x24);
    let root_b = root(e, body_b);
    let constant: f64 = e.global(SLOPE_CONSTANT);
    e.mem.set_u32(hit + 0x48, root_b);
    e.mem.set_u32(hit + 0x24, 0);
    let key_b = e.mem.u32(e.mem.u32(event + 0x24) + 4);
    e.mem.set_u32(hit + 0x4c, key_b);
    let limit = e.call(CRT_COSINE, &args![constant]).f64() as f32;
    let limit = x87_quiet(limit);

    let body_b = e.mem.u32(event + 0x24);
    let shape = e.mem.u32(body_b);
    if e.mem.u32(shape + 0xc) != 3 {
        return;
    }
    e.mem.set_u32(hit + 0x24, 2);
    let v0 = lanes(e, shape + 0x20);
    let v1 = lanes(e, shape + 0x30);
    let v2 = lanes(e, shape + 0x40);
    let a = [0, 1, 2, 3].map(|i| v1[i] - v0[i]);
    let b = [0, 1, 2, 3].map(|i| v2[i] - v1[i]);
    // `SHUFPS 0xC9` is (y, z, x, w), `0xD2` is (z, x, y, w). The w lane is `w*w - w*w` as the
    // SSE code computes it (NaN, not 0, for an infinite w).
    #[allow(clippy::eq_op)]
    let normal = [
        b[2] * a[1] - b[1] * a[2],
        b[0] * a[2] - b[2] * a[0],
        b[1] * a[0] - b[0] * a[1],
        b[3] * a[3] - b[3] * a[3],
    ];
    let sum = normal[2] * normal[2] + (normal[1] * normal[1] + normal[0] * normal[0]);
    let estimate = rsqrt_estimate(sum);
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == zero { 0.0 } else { refined };
    let scaled = normal.map(|lane| scale * lane);
    let motion = e.mem.u32(body_b + 8);
    let contact_normal = lanes(e, hit + 0x10);
    let rotated = e.with_stack(0x10, |e, local| {
        for (i, lane) in scaled.into_iter().enumerate() {
            e.mem.set_f32(local.addr() + 4 * i as u32, lane);
        }
        e.call(SET_ROTATED_DIR, &args![local, motion, local]);
        lanes(e, local.addr())
    });
    // `FLDZ`, `FCOMP`, `TEST AH,0x41`: negated only when `0 > dot`.
    let mut facing_normal = rotated;
    if 0.0 > dot(rotated, contact_normal) {
        let sign = lanes(e, SIGN_MASK);
        facing_normal =
            [0, 1, 2, 3].map(|i| f32::from_bits(rotated[i].to_bits() ^ sign[i].to_bits()));
    }
    let alignment = dot(facing_normal, contact_normal);
    // `TEST AH,0x5` / `JP`: only a strict `limit < alignment`.
    if limit < alignment {
        e.mem.set_u32(hit + 0x24, 1);
    }
    typed_call!(FAMILY, 0x00cd_3080, fn_00cd3080(e, this));
}

// Typed from 00cd3ad0
/// `bhkCharacterPointCollector::`scalar deleting destructor'` (Xbox PDB): destroys the
/// collector and, when bit 0 of `flags` is set and `this` is not null, frees 0x3A0 bytes through
/// the allocator's slot 8. Returns `this`.
pub fn bhk_character_point_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BhkCharacterPointCollector>,
    flags: u8,
) -> Ptr<BhkCharacterPointCollector> {
    typed_call!(
        FAMILY,
        0x00cd_3490,
        bhk_character_point_collector_dtor(e, this)
    );
    if flags & 1 != 0 && !this.is_null() {
        let allocator = allocator(e);
        e.vcall(allocator, 8, &args![this, 0x3a0u32]);
    }
    this
}
