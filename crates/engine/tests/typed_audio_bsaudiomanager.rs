//! The differential tests of the `BSAudioManager` functions of the audio family
//! (`engine_typed::audio::bsaudiomanager`) against their translations from
//! `crates/engine-bs/src/units/bsaudio/bsaudiomanager.rs`. Each test builds the manager, the
//! statics and the objects it needs in the engine's memory and stubs the game functions outside
//! the family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::audio;
use engine_typed::audio::bsaudiomanager::{BSAudioManager, BSSoundMessage};

/// The word that records the singleton was built.
const MANAGER_GUARD: u32 = 0x011f_7078;
/// The word that points at the `BSAudio` object.
const AUDIO: u32 = 0x011f_6d98;
/// The `BSAudio` object itself (the storage the pointer points at).
const AUDIO_OBJECT: u32 = 0x011f_7080;
/// The default message vector.
const DEFAULT_VECTOR: u32 = 0x011f_426c;
/// The `bAudioEnabled` setting.
const AUDIO_ENABLED_SETTING: u32 = 0x011f_6da0;
/// The debug-information setting.
const DEBUG_INFORMATION_SETTING: u32 = 0x011f_6e60;
/// The cache setting (also the byte `Shutdown` clears).
const CACHE_SETTING: u32 = 0x011f_6ec0;
/// The audio cache size and the largest cached sound (KB).
const CACHE_SIZE_SETTING: u32 = 0x011f_6ecc;
const MAX_SOUND_SIZE_SETTING: u32 = 0x011f_6ed8;
/// The master volume multiplier.
const MASTER_VOLUME_MULT: u32 = 0x011f_6e78;
/// The thread processor word.
const THREAD_PROCESSOR: u32 = 0x011f_6ee4;
/// The time multiplier.
const TIME_MULTIPLIER: u32 = 0x011a_c3a0;
/// The load queue object.
const LOAD_QUEUE: u32 = 0x0120_2d98;
/// A word the precache callbacks read their answer from.
const PRECACHE_ANSWER: u32 = 0x011f_4260;
/// The stand-in of a map's hash slot (slot 4): the bucket of a key in a four-bucket map.
const MAP_HASH_STUB: u32 = 0x00ff_2400;

/// Every static page the batch's code reads.
const STATIC_PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0101_7000,
    0x0101_a000,
    0x0102_9000,
    0x0103_4000,
    0x0108_2000,
    0x0108_8000,
    0x010a_3000,
    0x011a_c000,
    0x011c_4000,
    0x011f_4000,
    0x011f_6000,
    0x011f_7000,
    0x0120_2000,
];

/// The thread id the audio thread runs under.
const AUDIO_THREAD_ID: u32 = 7;

/// The TLS word the audio methods set while they run.
const AUDIO_TLS_CONTEXT: u32 = 0x2b4;

/// A bit of a case word as the byte a flag field takes.
fn bit(word: u32, index: u32) -> u8 {
    u8::from(word & (1 << index) != 0)
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn float_ret(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// Points `object`'s vtable at a table whose slots hold the given targets.
fn install_vtable(e: &mut Engine, object: u32, slots: &[(u32, u32)]) {
    let vtable = e.mem.alloc(0x80);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(object, vtable);
}

/// The manager a queued-message test needs: the free-message pool filled and the audio
/// enabled flag from the case.
fn queued(e: &mut Engine, enabled: u32) -> Ptr<BSAudioManager> {
    let this = queue_world(e);
    e.mem.set_u8(AUDIO_OBJECT + 5, enabled as u8);
    this
}

/// The audio TLS context word, set as the audio methods set it.
fn set_context(e: &mut Engine, value: u32) {
    let at = e.tls() + AUDIO_TLS_CONTEXT;
    e.mem.set_u32(at, value);
}

/// The list helpers over a `NiTPointerList` `{head, tail, count}` with nodes
/// `{next, prev, element}`.
fn list_remove_head(e: &mut Engine, list: u32) -> u32 {
    let node = e.mem.u32(list);
    if node == 0 {
        return 0;
    }
    let next = e.mem.u32(node);
    e.mem.set_u32(list, next);
    if next != 0 {
        e.mem.set_u32(next + 4, 0);
    } else {
        e.mem.set_u32(list + 4, 0);
    }
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count.wrapping_sub(1));
    let element = e.mem.u32(node + 8);
    e.mem.free(node);
    element
}

fn list_add_head(e: &mut Engine, list: u32, element: u32) {
    let node = e.mem.alloc(12);
    let head = e.mem.u32(list);
    e.mem.set_u32(node, head);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(node + 8, element);
    if head != 0 {
        e.mem.set_u32(head + 4, node);
    } else {
        e.mem.set_u32(list + 4, node);
    }
    e.mem.set_u32(list, node);
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count.wrapping_add(1));
}

fn list_append(e: &mut Engine, list: u32, element: u32) {
    let node = e.mem.alloc(12);
    let tail = e.mem.u32(list + 4);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + 4, tail);
    e.mem.set_u32(node + 8, element);
    if tail != 0 {
        e.mem.set_u32(tail, node);
    } else {
        e.mem.set_u32(list, node);
    }
    e.mem.set_u32(list + 4, node);
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count.wrapping_add(1));
}

fn list_clear(e: &mut Engine, list: u32) {
    while e.mem.u32(list) != 0 {
        list_remove_head(e, list);
    }
    e.mem.set_u32(list + 4, 0);
    e.mem.set_u32(list + 8, 0);
}

/// The map helpers over a `NiTPointerMap` `{vtable, buckets, table, count}` with nodes
/// `{next, key, value}`; the hash is `key % buckets`.
fn map_bucket(e: &Engine, map: u32, key: u32) -> u32 {
    let buckets = e.mem.u32(map + 4);
    let table = e.mem.u32(map + 8);
    table + 4 * (key % buckets.max(1))
}

fn map_get(e: &mut Engine, map: u32, key: u32, value_out: u32) -> bool {
    let mut node = e.mem.u32(map_bucket(e, map, key));
    while node != 0 {
        if e.mem.u32(node + 4) == key {
            e.mem.set_u32(value_out, e.mem.u32(node + 8));
            return true;
        }
        node = e.mem.u32(node);
    }
    false
}

fn map_set(e: &mut Engine, map: u32, key: u32, value: u32) {
    let bucket = map_bucket(e, map, key);
    let mut node = e.mem.u32(bucket);
    while node != 0 {
        if e.mem.u32(node + 4) == key {
            e.mem.set_u32(node + 8, value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.mem.alloc(12);
    e.mem.set_u32(node, e.mem.u32(bucket));
    e.mem.set_u32(node + 4, key);
    e.mem.set_u32(node + 8, value);
    e.mem.set_u32(bucket, node);
    let count = e.mem.u32(map + 0xc);
    e.mem.set_u32(map + 0xc, count.wrapping_add(1));
}

fn map_remove(e: &mut Engine, map: u32, key: u32) -> bool {
    let bucket = map_bucket(e, map, key);
    let mut previous = 0;
    let mut node = e.mem.u32(bucket);
    while node != 0 {
        if e.mem.u32(node + 4) == key {
            let next = e.mem.u32(node);
            if previous != 0 {
                e.mem.set_u32(previous, next);
            } else {
                e.mem.set_u32(bucket, next);
            }
            e.mem.free(node);
            let count = e.mem.u32(map + 0xc);
            e.mem.set_u32(map + 0xc, count.wrapping_sub(1));
            return true;
        }
        previous = node;
        node = e.mem.u32(node);
    }
    false
}

fn map_clear(e: &mut Engine, map: u32) {
    let buckets = e.mem.u32(map + 4);
    let table = e.mem.u32(map + 8);
    for index in 0..buckets {
        let mut node = e.mem.u32(table + 4 * index);
        while node != 0 {
            let next = e.mem.u32(node);
            e.mem.free(node);
            node = next;
        }
        e.mem.set_u32(table + 4 * index, 0);
    }
    e.mem.set_u32(map + 0xc, 0);
}

fn map_next(e: &mut Engine, map: u32, position_slot: u32, key_out: u32, value_out: u32) {
    let node = e.mem.u32(position_slot);
    if node == 0 {
        return;
    }
    let key = e.mem.u32(node + 4);
    e.mem.set_u32(key_out, key);
    e.mem.set_u32(value_out, e.mem.u32(node + 8));
    let next = e.mem.u32(node);
    if next != 0 {
        e.mem.set_u32(position_slot, next);
        return;
    }
    let buckets = e.mem.u32(map + 4);
    let table = e.mem.u32(map + 8);
    let mut index = key % buckets.max(1) + 1;
    while index < buckets {
        let candidate = e.mem.u32(table + 4 * index);
        if candidate != 0 {
            e.mem.set_u32(position_slot, candidate);
            return;
        }
        index += 1;
    }
    e.mem.set_u32(position_slot, 0);
}

/// The map constructor: `buckets` buckets, an empty table, no vtable (the caller sets it).
fn map_construct(e: &mut Engine, map: u32, buckets: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, buckets);
    let table = e.mem.alloc(buckets * 4);
    e.mem.set_u32(map + 8, table);
    e.mem.set_u32(map + 0xc, 0);
}

/// The message stack push and pop over `{count, bottomless, top, time}`.
fn message_push(e: &mut Engine, stack: u32, message: u32) {
    e.mem.set_u32(message + 0xc, e.mem.u32(stack + 8));
    e.mem.set_u32(stack + 8, message);
    let count = e.mem.u32(stack);
    e.mem.set_u32(stack, count.wrapping_add(1));
}

fn message_pop(e: &mut Engine, stack: u32) -> u32 {
    let top = e.mem.u32(stack + 8);
    if top != 0 {
        e.mem.set_u32(stack + 8, e.mem.u32(top + 0xc));
        e.mem.set_u32(top + 0xc, 0);
        let count = e.mem.u32(stack);
        e.mem.set_u32(stack, count.wrapping_sub(1));
        return top;
    }
    if e.mem.u8(stack + 4) != 0 {
        let message = e.mem.alloc(0x20);
        e.mem.set_u32(message + 0xc, 0);
        return message;
    }
    0
}

/// Every external callee the batch's code reaches, with a stand-in that keeps a plain
/// implementation of its effect.
fn world(e: &mut Engine) {
    for &page in STATIC_PAGES {
        e.map(page, 0x1000);
    }
    // The random generator's state word.
    e.map(0x0300_0000, 0x1000);
    // A virtual call passes `this` first, then the key.
    e.register(MAP_HASH_STUB, |_, a| ret(a[1] % 4));
    // The singleton is already built unless a test says otherwise, and the audio pointer
    // names the audio object.
    e.mem.set_u32(MANAGER_GUARD, 1);
    e.mem.set_u32(AUDIO, AUDIO_OBJECT);
    // The default message vector, and the volume settings.
    for (index, value) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(DEFAULT_VECTOR + 4 * index as u32, *value);
    }
    // Imports.
    for address in [
        0x00fd_f05c, // EnterCriticalSection
        0x00fd_f100, // LeaveCriticalSection
        0x00fd_f054, // InitializeCriticalSection
        0x00fd_f058, // DeleteCriticalSection
        0x00fd_f1c8, // WaitForSingleObject
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x00fd_f060, |e, _| ret(e.clock_ms)); // GetTickCount
    e.register(0x00fd_f1c0, |e, a| {
        // InterlockedIncrement
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register(0x00fd_f1c4, |e, a| {
        // InterlockedDecrement
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register(0x00fd_f1b0, |_, _| ret(1)); // TryEnterCriticalSection
    e.register(0x00fd_f1d0, |_, _| ret(AUDIO_THREAD_ID)); // GetCurrentThreadId
    e.register(0x00fd_f1b4, |_, _| ret(1)); // ReleaseSemaphore
                                            // The memory manager.
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1]))); // Allocate
    e.register(0x00aa_4060, |e, a| {
        if a[1] != 0 {
            e.mem.free(a[1]);
        }
        Ret::default()
    });
    e.register(0x00aa_10f0, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
    // The CRT helpers.
    e.register(0x00ec_658f, |_, _| ret(0)); // _atexit
    e.register(0x00ec_782f, |e, a| {
        // _eh_vector_constructor_iterator_: element size, count, constructor.
        for index in 0..a[2] {
            e.call(a[3], &args![a[0] + index * a[1]]);
        }
        Ret::default()
    });
    e.register(0x00ec_5fce, |e, a| {
        // _eh_vector_destructor_iterator_
        for index in 0..a[2] {
            e.call(a[3], &args![a[0] + index * a[1]]);
        }
        Ret::default()
    });
    e.register(0x00ec_61c0, |e, a| {
        // memset
        for offset in 0..a[2] {
            e.mem.set_u8(a[0] + offset, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x00ec_65a6, |e, a| {
        // strcpy_s: copies up to the size, stopping at the source's end.
        let mut offset = 0;
        loop {
            let byte = e.mem.u8(a[2] + offset);
            if offset + 1 >= a[1] {
                e.mem.set_u8(a[0] + offset, 0);
                break;
            }
            e.mem.set_u8(a[0] + offset, byte);
            if byte == 0 {
                break;
            }
            offset += 1;
        }
        ret(0)
    });
    e.register(0x00ec_62c0, |_, a| {
        // _ftol2: the double in ST0, truncated to a signed word.
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret(engine_core::x87::fistp_chop(value) as u32)
    });
    e.register(0x00ec_6cde, |_, a| {
        // fabs
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        float_ret(value.abs())
    });
    e.register(0x00a1_b940, |_, _| Ret::default()); // message list constructor
    e.register(0x00a1_bbd0, |_, _| Ret::default()); // message list destructor
    e.register(0x00ec_adb8, |e, _| {
        // _rand: a small generator over its state word at 0x0300_0010.
        let state = e.mem.u32(0x0300_0010);
        let next = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
        e.mem.set_u32(0x0300_0010, next);
        ret((next >> 16) & 0x7fff)
    });
    // Messages, sounds and the pools.
    e.register(0x00ae_7510, |_, _| Ret::default()); // stack constructor
    e.register(0x00ae_7550, |_, _| Ret::default()); // stack destructor
    e.register(0x00ae_75f0, |e, a| {
        message_push(e, a[0], a[1]);
        Ret::default()
    });
    e.register(0x00ae_76b0, |e, a| ret(message_pop(e, a[0])));
    e.register(0x00ae_77d0, |_, a| ret(a[0])); // thread constructor
    e.register(0x00ae_78e0, |_, _| Ret::default()); // semaphore signal
    e.register(0x00ae_8650, |_, a| ret(a[0])); // message constructor
    e.register(0x00ae_86d0, |_, _| Ret::default()); // message destructor
    e.register(0x00ae_7990, |e, a| {
        // message assignment: every word
        for offset in (0..0x20).step_by(4) {
            let word = e.mem.u32(a[1] + offset);
            e.mem.set_u32(a[0] + offset, word);
        }
        ret(a[0])
    });
    e.register(0x00ae_89f0, |_, _| Ret::default()); // sound info constructor
    e.register(0x00ae_8a40, |_, a| ret(a[0])); // sound info copy constructor
    e.register(0x00ae_8af0, |_, _| Ret::default()); // sound info destructor
    e.register(0x00ae_7920, |e, a| {
        let bytes = e.mem.bytes(a[1], 0x254);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register(0x00ae_8770, |_, _| Ret::default()); // debug info constructor
    e.register(0x00ae_8830, |_, _| Ret::default()); // debug info destructor
    e.register(0x00ae_88c0, |e, a| {
        let bytes = e.mem.bytes(a[1], 0x23c);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    // Lists and maps.
    e.register(0x00ae_7b40, |e, a| {
        map_construct(e, a[0], a[1]);
        Ret::default()
    });
    e.register(0x00ae_7bc0, |e, a| {
        map_construct(e, a[0], a[1]);
        Ret::default()
    });
    e.register(0x00ae_7c40, |e, a| {
        map_construct(e, a[0], a[1]);
        Ret::default()
    });
    e.register(0x00ae_91f0, |e, a| {
        map_clear(e, a[0]);
        Ret::default()
    });
    e.register(0x00ae_8370, |e, a| {
        list_clear(e, a[0]);
        Ret::default()
    });
    e.register(0x00a0_c850, |e, a| {
        map_next(e, a[0], a[1], a[2], a[3]);
        Ret::default()
    });
    e.register(0x00a1_e380, |e, a| {
        ret(u32::from(map_get(e, a[0], a[1], a[2])))
    });
    e.register(0x00a1_e240, |e, a| {
        ret(u32::from(map_remove(e, a[0], a[1])))
    });
    e.register(0x00a0_c6c0, |e, a| {
        map_set(e, a[0], a[1], a[2]);
        Ret::default()
    });
    e.register(0x00a0_c9f0, |e, a| {
        list_add_head(e, a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    e.register(0x00ae_8010, |e, a| {
        // pop tail
        let tail = e.mem.u32(a[0] + 4);
        if tail == 0 {
            return ret(0);
        }
        let previous = e.mem.u32(tail + 4);
        e.mem.set_u32(a[0] + 4, previous);
        if previous != 0 {
            e.mem.set_u32(previous, 0);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count.wrapping_sub(1));
        let element = e.mem.u32(tail + 8);
        e.mem.free(tail);
        ret(element)
    });
    e.register(0x00ae_8090, |e, a| {
        // remove the node at *slot, then *slot = next
        let node = e.mem.u32(a[1]);
        if node == 0 {
            return ret(0);
        }
        let next = e.mem.u32(node);
        let previous = e.mem.u32(node + 4);
        e.mem.set_u32(a[1], next);
        if previous != 0 {
            e.mem.set_u32(previous, next);
        } else {
            e.mem.set_u32(a[0], next);
        }
        if next != 0 {
            e.mem.set_u32(next + 4, previous);
        } else {
            e.mem.set_u32(a[0] + 4, previous);
        }
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count.wrapping_sub(1));
        let element = e.mem.u32(node + 8);
        e.mem.free(node);
        ret(element)
    });
    e.register(0x0043_a010, |e, _| ret(e.mem.alloc(12))); // new node
    e.register(0x00a1_1db0, |e, a| {
        // link a node at the tail
        let node = a[1];
        let tail = e.mem.u32(a[0] + 4);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, tail);
        if tail != 0 {
            e.mem.set_u32(tail, node);
        } else {
            e.mem.set_u32(a[0], node);
        }
        e.mem.set_u32(a[0] + 4, node);
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count.wrapping_add(1));
        Ret::default()
    });
    e.register(0x00ae_7f90, |e, a| ret(list_remove_head(e, a[0])));
    e.register(0x00ae_8bf0, |e, a| {
        list_append(e, a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    // Smart pointers.
    e.register(0x006e_5cc0, |e, a| {
        // NiPointer::operator=: releases the old object, takes the new one.
        let old = e.mem.u32(a[0]);
        let new = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], new);
        if old != 0 && old != new {
            // The released object is dropped by the caller's own bookkeeping here.
        }
        Ret::default()
    });
    e.register(0x0045_cec0, |_, _| Ret::default());
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x00c4_5830, |_, _| Ret::default()); // release a message's pointer
                                                    // The audio thread.
    e.register(0x00aa_6430, |_, _| Ret::default()); // thread initialize
    e.register(0x00aa_6540, |_, _| Ret::default()); // set name
    e.register(0x00aa_6550, |_, _| Ret::default()); // set processor
    e.register(0x00aa_2740, |_, _| Ret::default()); // set thread name
    e.register(0x00aa_64f0, |_, _| Ret::default()); // thread finish
    e.register(0x00ae_a100, |_, _| Ret::default()); // synch timer update
                                                    // The sound helpers.
    e.register(0x00ae_9d80, |e, a| {
        // a name hash: the length and the first byte
        let text = e.mem.cstr(a[0]);
        ret(text.len() as u32 * 0x10001 + u32::from(text.first().copied().unwrap_or(0)))
    });
    e.register(0x00ae_9d50, |e, a| {
        let text = e.mem.cstr(a[0] + 0x36);
        e.mem.set_u32(a[0] + 0x144, text.len() as u32 + 1);
        e.mem.set_u32(a[0] + 0x148, text.len() as u32 + 2);
        Ret::default()
    });
    e.register(0x00ae_9b50, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 0x08) & 4 != 0))
    });
    e.register(0x00ae_9cf0, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 0x08) & 1 != 0))
    });
    e.register(0x00ae_9d10, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 0x08) & 2 != 0))
    });
    e.register(0x00ae_6f50, |e, a| {
        // the load task constructor: the sound at +0x30
        e.mem.set_u32(a[0] + 0x30, a[1]);
        ret(a[0])
    });
    // The log and text helpers.
    e.register(0x005b_5e40, |_, _| Ret::default()); // debug print
    sound_slots(e);
    e.register(0x00ec_6370, |e, a| {
        // strcpy
        let mut offset = 0;
        loop {
            let byte = e.mem.u8(a[1] + offset);
            e.mem.set_u8(a[0] + offset, byte);
            if byte == 0 {
                break;
            }
            offset += 1;
        }
        ret(a[0])
    });
}

/// A manager object: its four maps constructed (4 buckets each), the audio initialized and
/// the two message indexes set.
fn manager(e: &mut Engine) -> Ptr<BSAudioManager> {
    let this = e.new_object::<BSAudioManager>();
    for offset in [0x54u32, 0x64, 0x74, 0x84] {
        map_construct(e, this.addr() + offset, 4);
    }
    e.mem.set_u32(this.addr() + 0x04, 0); // the message list index
    e.mem.set_u32(this.addr() + 0x08, 1); // the processing list index
    e.mem.set_u32(this.addr() + 0x180, 1); // the next sound id
    e.mem.set_u32(AUDIO_OBJECT + 5, 1);
    this
}

/// A manager object with four queued free messages.
fn queue_world(e: &mut Engine) -> Ptr<BSAudioManager> {
    world(e);
    let this = manager(e);
    let mut head = 0;
    for _ in 0..4 {
        let message = e.mem.alloc(0x20);
        e.mem.set_u32(message + 0xc, head);
        head = message;
    }
    e.mem.set_u32(this.addr() + 0x24 + 8, head);
    e.mem.set_u32(this.addr() + 0x24, 4);
    this
}

/// A sound-state record at `address` (the map's value) holding `id`, a volume, a duration and
/// whether it is playing.
fn state_record(e: &mut Engine, id: u32, playing: u8) -> u32 {
    let record = e.mem.alloc(0x254);
    e.mem.set_u32(record, id);
    e.mem.set_u32(record + 4, 0x3f80_0000); // 1.0
    e.mem.set_u32(record + 8, 0x3f00_0000); // 0.5
    e.mem.set_u32(record + 0xc, 0x77);
    e.mem.set_u32(record + 0x10, 0x1234);
    e.mem.set_u8(record + 0x14, playing);
    record
}

/// [`map_set`] of a new [`state_record`] under `key`.
fn map_set_record(e: &mut Engine, map: u32, key: u32, id: u32, playing: u8) {
    let record = state_record(e, id, playing);
    map_set(e, map, key, record);
}

/// The stand-ins a sound's virtual slots point at.
const SLOT_DESTRUCTOR: u32 = 0x00ff_2100;
const SLOT_IS_PLAYING: u32 = 0x00ff_2104;
const SLOT_IS_PAUSED: u32 = 0x00ff_210c;
const SLOT_GET_VOLUME: u32 = 0x00ff_2110;
const SLOT_SET_INAUDIBLE: u32 = 0x00ff_2114;
const SLOT_SET_ENVIRONMENT: u32 = 0x00ff_2118;
const SLOT_OPEN: u32 = 0x00ff_2124;
const SLOT_PREPARE: u32 = 0x00ff_2128;
const SLOT_COPY: u32 = 0x00ff_212c;
const SLOT_PLAY: u32 = 0x00ff_2130;
const SLOT_PAUSE: u32 = 0x00ff_2134;
const SLOT_STOP: u32 = 0x00ff_2138;
const SLOT_SET_VOLUME: u32 = 0x00ff_213c;
const SLOT_UPDATE: u32 = 0x00ff_2144;
const SLOT_PROCESS_DATA_REQUEST: u32 = 0x00ff_2148;
const SLOT_SET_EMITTER_POSITION: u32 = 0x00ff_214c;
const SLOT_GET_EMITTER_POSITION: u32 = 0x00ff_2154;
const SLOT_SET_MIN_MAX: u32 = 0x00ff_215c;
const SLOT_SET_ATTENUATION_CURVE: u32 = 0x00ff_2160;
const SLOT_SET_FREQUENCY: u32 = 0x00ff_2164;
const SLOT_GET_FREQUENCY: u32 = 0x00ff_2168;
const SLOT_SEEK: u32 = 0x00ff_216c;

/// A sound's test behaviour word and values: bit 0 playing, bit 1 paused, bit 2 positioned,
/// plus a volume and a frequency.
const SOUND_BEHAVIOUR: u32 = 0x1f0;
const SOUND_VOLUME: u32 = 0x1f4;
const SOUND_FREQUENCY: u32 = 0x1f8;

/// Registers the sound slots' stand-ins.
fn sound_slots(e: &mut Engine) {
    e.register(SLOT_DESTRUCTOR, |_, _| Ret::default());
    e.register(SLOT_IS_PLAYING, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + SOUND_BEHAVIOUR) & 1 != 0))
    });
    e.register(SLOT_IS_PAUSED, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + SOUND_BEHAVIOUR) & 2 != 0))
    });
    e.register(SLOT_GET_VOLUME, |e, a| {
        float_ret(f64::from(e.mem.f32(a[0] + SOUND_VOLUME)))
    });
    e.register(SLOT_GET_FREQUENCY, |e, a| {
        float_ret(f64::from(e.mem.f32(a[0] + SOUND_FREQUENCY)))
    });
    e.register(SLOT_GET_EMITTER_POSITION, |e, a| {
        e.mem.set_f32(a[1], 7.0);
        e.mem.set_f32(a[1] + 4, 8.0);
        e.mem.set_f32(a[1] + 8, 9.0);
        ret(a[1])
    });
    for address in [
        SLOT_SET_INAUDIBLE,
        SLOT_SET_ENVIRONMENT,
        SLOT_OPEN,
        SLOT_PREPARE,
        SLOT_COPY,
        SLOT_PLAY,
        SLOT_PAUSE,
        SLOT_STOP,
        SLOT_SET_VOLUME,
        SLOT_UPDATE,
        SLOT_PROCESS_DATA_REQUEST,
        SLOT_SET_EMITTER_POSITION,
        SLOT_SET_MIN_MAX,
        SLOT_SET_ATTENUATION_CURVE,
        SLOT_SET_FREQUENCY,
        SLOT_SEEK,
    ] {
        e.register(address, |_, _| Ret::default());
    }
}

/// A sound object with `type_flags` and `state_flags`, its slots pointing at the stand-ins.
fn sound_object(e: &mut Engine, type_flags: u32, state_flags: u32) -> u32 {
    let sound = e.mem.alloc(0x200);
    e.mem.set_u32(sound + 0x08, type_flags);
    e.mem.set_u32(sound + 0x10, state_flags);
    e.mem.set_u32(sound + 0x04, 0x1234);
    e.mem.set_u32(sound + SOUND_BEHAVIOUR, 0);
    e.mem.set_f32(sound + SOUND_VOLUME, 0.5);
    e.mem.set_f32(sound + SOUND_FREQUENCY, 1.0);
    let vtable = e.mem.alloc(0x70);
    for (slot, target) in [
        (0x00, SLOT_DESTRUCTOR),
        (0x04, SLOT_IS_PLAYING),
        (0x08, SLOT_DESTRUCTOR),
        (0x0c, SLOT_IS_PAUSED),
        (0x10, SLOT_GET_VOLUME),
        (0x14, SLOT_SET_INAUDIBLE),
        (0x18, SLOT_SET_ENVIRONMENT),
        (0x24, SLOT_OPEN),
        (0x28, SLOT_PREPARE),
        (0x2c, SLOT_COPY),
        (0x30, SLOT_PLAY),
        (0x34, SLOT_PAUSE),
        (0x38, SLOT_STOP),
        (0x3c, SLOT_SET_VOLUME),
        (0x44, SLOT_UPDATE),
        (0x48, SLOT_PROCESS_DATA_REQUEST),
        (0x4c, SLOT_SET_EMITTER_POSITION),
        (0x54, SLOT_GET_EMITTER_POSITION),
        (0x5c, SLOT_SET_MIN_MAX),
        (0x60, SLOT_SET_ATTENUATION_CURVE),
        (0x64, SLOT_SET_FREQUENCY),
        (0x68, SLOT_GET_FREQUENCY),
        (0x6c, SLOT_SEEK),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(sound, vtable);
    sound
}

// ---------------------------------------------------------------------------
// The singleton, construction and teardown.

#[test]
fn bsaudiomanager_00ad9060() {
    for guard in [0u32, 1, 2] {
        Diff::new(entry!(
            0x00ad9060,
            audio::bsaudiomanager::bs_audio_manager_q_instance() -> Ptr<BSAudioManager>
        ))
        .family(&audio::AUDIO)
        .setup(move |e, _| {
            world(e);
            e.mem.set_u32(MANAGER_GUARD, guard);
            vec![]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn bsaudiomanager_00ad90e0() {
    Diff::new(entry!(
        0x00ad90e0,
        audio::bsaudiomanager::fn_00ad90e0(Ptr<BSAudioManager>) -> Ptr<BSAudioManager>
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        let this = e.new_object::<BSAudioManager>();
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ad93f0() {
    Diff::new(entry!(
        0x00ad93f0,
        audio::bsaudiomanager::fn_00ad93f0(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = e.new_object::<BSAudioManager>();
        for offset in [0x54u32, 0x64, 0x74, 0x84] {
            map_construct(e, this.addr() + offset, 4);
            if c.word(0) != 0 {
                map_set(e, this.addr() + offset, 7, 0x100);
                map_set(e, this.addr() + offset, 9, 0x104);
            }
        }
        for offset in [0x94u32, 0x124] {
            list_append(e, this.addr() + offset, 0x1000);
            list_append(e, this.addr() + offset, 0x1004);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ad9640() {
    Diff::new(entry!(
        0x00ad9640,
        audio::bsaudiomanager::bs_audio_manager_initialize(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        e.mem.set_u8(AUDIO_ENABLED_SETTING, c.word(0) as u8);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ad9870() {
    Diff::new(entry!(
        0x00ad9870,
        audio::bsaudiomanager::bs_audio_manager_shutdown(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let n = c.word(0);
        e.mem.set_u8(AUDIO_OBJECT + 6, bit(n, 0));
        e.mem.set_u8(AUDIO_OBJECT + 4, bit(n, 1));
        e.set(this, BSAudioManager::bPrecacheCompleted, true);
        // A message in each message list.
        for list in [this.addr() + 0x0c, this.addr() + 0x18] {
            let node = e.mem.alloc(0x20);
            list_append(e, list, node);
        }
        // The audio thread object.
        let thread = e.mem.alloc(0x4c);
        install_vtable(e, thread, &[(0, SLOT_DESTRUCTOR)]);
        e.set(this, BSAudioManager::pUpdateThread, thread);
        // One sound and one state record.
        let sound = sound_object(e, 0, 0);
        map_set(e, this.addr() + 0x54, 3, sound);
        map_set_record(e, this.addr() + 0x64, 3, 3, 1);
        map_set_record(e, this.addr() + 0x74, 3, 3, 1);
        map_set(e, this.addr() + 0x84, 3, 0x2000);
        // The cache list.
        let cached = sound_object(e, 0x2000_0000, 0);
        list_append(e, this.addr() + 0x94, cached);
        e.set(this, BSAudioManager::iCurrentCachSize, 0x500);
        e.mem.set_u8(CACHE_SETTING, bit(n, 2));
        e.mem.set_u32(CACHE_SIZE_SETTING, 1);
        let block = e.mem.alloc(0x40);
        e.set(this, BSAudioManager::pPauseEntries, block);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ad9da0() {
    Diff::new(entry!(
        0x00ad9da0,
        audio::bsaudiomanager::fn_00ad9da0(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        for index in 0..6u32 {
            e.mem
                .set_u32(0x011f_6e18 + index * 12, c.f32(index as usize).to_bits());
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ada300() {
    Diff::new(entry!(
        0x00ada300,
        audio::bsaudiomanager::fn_00ada300(Ptr<BSAudioManager>, f32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::F32, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        vec![this.addr(), c.f32(0).to_bits(), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The message pools.

#[test]
fn bsaudiomanager_00adad60() {
    Diff::new(entry!(
        0x00adad60,
        audio::bsaudiomanager::fn_00adad60(Ptr<BSAudioManager>) -> Ptr<BSSoundMessage>
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        // An empty stack: the pop either makes a new message (bottomless) or gives 0.
        e.mem.set_u32(this.addr() + 0x24 + 8, 0);
        e.mem.set_u32(this.addr() + 0x24, 0);
        e.mem.set_u8(this.addr() + 0x24 + 4, c.word(0) as u8);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adad80() {
    Diff::new(entry!(
        0x00adad80,
        audio::bsaudiomanager::bs_audio_manager_free_message(
            Ptr<BSAudioManager>,
            Ptr<BSSoundMessage>,
        )
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let this = queue_world(e);
        let n = c.word(0);
        let message = e.mem.alloc(0x20);
        let object = if n & 1 != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object + 4, if n & 2 != 0 { 2 } else { 1 });
            install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
            object
        } else {
            0
        };
        e.mem.set_u32(message + 0x10, object);
        vec![this.addr(), message]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adaf80() {
    Diff::new(entry!(
        0x00adaf80,
        audio::bsaudiomanager::fn_00adaf80(Ptr<BSAudioManager>) -> Ptr<BSSoundMessage>
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        e.mem.set_u32(this.addr() + 0x34 + 8, 0);
        e.mem.set_u32(this.addr() + 0x34, 0);
        e.mem.set_u8(this.addr() + 0x34 + 4, c.word(0) as u8);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adafa0() {
    Diff::new(entry!(
        0x00adafa0,
        audio::bsaudiomanager::bs_audio_manager_free_queue_message(
            Ptr<BSAudioManager>,
            Ptr<BSSoundMessage>,
        )
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let this = queue_world(e);
        let n = c.word(0);
        let message = e.mem.alloc(0x20);
        let object = if n & 1 != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object + 4, if n & 2 != 0 { 2 } else { 1 });
            install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
            object
        } else {
            0
        };
        e.mem.set_u32(message + 0x10, object);
        vec![this.addr(), message]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb1a0() {
    Diff::new(entry!(
        0x00adb1a0,
        audio::bsaudiomanager::fn_00adb1a0(
            Ptr<BSAudioManager>,
            u32,
            u32,
            u32,
            u32,
            u32,
            f32,
            f32,
            f32,
        )
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::Of(&[0, 1, 0x2a]),
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        let this = queue_world(e);
        e.mem.set_u8(AUDIO_OBJECT + 5, c.word(4) as u8);
        let pointer = if c.word(0) & 1 != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object + 4, 3);
            install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
            object
        } else {
            0
        };
        // An empty stack: the bottomless pop makes the message.
        e.mem.set_u32(this.addr() + 0x24 + 8, 0);
        e.mem.set_u8(this.addr() + 0x24 + 4, 1);
        e.mem.set_u32(this.addr() + 0x04, c.word(0) & 1);
        vec![
            this.addr(),
            c.word(0) & 0xff,
            c.word(1),
            c.word(2),
            c.word(3),
            pointer,
            c.f32(5).to_bits(),
            c.f32(6).to_bits(),
            c.f32(7).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The play wrappers.

#[test]
fn bsaudiomanager_00adb3e0() {
    Diff::new(entry!(
        0x00adb3e0,
        audio::bsaudiomanager::bs_audio_manager_play(Ptr<BSAudioManager>, u32, u8) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(2) != 0 {
            let record = state_record(e, c.word(0), 1);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb4e0() {
    Diff::new(entry!(
        0x00adb4e0,
        audio::bsaudiomanager::bs_audio_manager_play_after(
            Ptr<BSAudioManager>,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(2) != 0 {
            let record = state_record(e, c.word(0), 1);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0), c.word(1), 0xdead]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc670() {
    Diff::new(entry!(
        0x00adc670,
        audio::bsaudiomanager::fn_00adc670(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(2) != 0 {
            let record = state_record(e, c.word(0), 1);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The state queries.

#[test]
fn bsaudiomanager_00adc7d0() {
    Diff::new(entry!(
        0x00adc7d0,
        audio::bsaudiomanager::bs_audio_manager_is_valid(Ptr<BSAudioManager>, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(1) != 0 {
            let id = if c.word(1) == 1 {
                c.word(0)
            } else {
                c.word(0) ^ 1
            };
            let record = state_record(e, id, 0);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc830() {
    Diff::new(entry!(
        0x00adc830,
        audio::bsaudiomanager::bs_audio_manager_get_duration(Ptr<BSAudioManager>, u32) -> u32
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(1) != 0 {
            let record = state_record(e, c.word(0), 0);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc8b0() {
    Diff::new(entry!(
        0x00adc8b0,
        audio::bsaudiomanager::bs_audio_manager_get_volume(Ptr<BSAudioManager>, u32) -> f32
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(1) != 0 {
            let record = state_record(e, c.word(0), 0);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc910() {
    Diff::new(entry!(
        0x00adc910,
        audio::bsaudiomanager::bs_audio_manager_is_playing(Ptr<BSAudioManager>, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = queue_world(e);
        match c.word(1) {
            0 => {}
            1 => {
                let record = state_record(e, c.word(0), 1);
                map_set(e, this.addr() + 0x64, c.word(0), record);
            }
            _ => {
                let record = state_record(e, c.word(0), 0);
                map_set(e, this.addr() + 0x64, c.word(0), record);
            }
        }
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc9a0() {
    Diff::new(entry!(
        0x00adc9a0,
        audio::bsaudiomanager::fn_00adc9a0(Ptr<BSAudioManager>, u32) -> u32
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(1) != 0 {
            let record = state_record(e, c.word(0), 0);
            map_set(e, this.addr() + 0x64, c.word(0), record);
        }
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The audio thread and Update.

#[test]
fn bsaudiomanager_00ad9f30() {
    Diff::new(entry!(
        0x00ad9f30,
        audio::bsaudiomanager::bs_audio_manager_start_audio_thread(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        e.mem.set_u32(THREAD_PROCESSOR, 3);
        match c.word(0) {
            0 => {
                let thread = e.mem.alloc(0x4c);
                e.set(this, BSAudioManager::pUpdateThread, thread);
            }
            1 => {
                let thread = e.mem.alloc(0x4c);
                e.mem.set_u32(thread + 0x24, 0x77);
                e.set(this, BSAudioManager::pUpdateThread, thread);
            }
            _ => {}
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ada020() {
    Diff::new(entry!(
        0x00ada020,
        audio::bsaudiomanager::bs_audio_manager_suspend_audio_thread(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(0) != 0 {
            let thread = e.mem.alloc(0x4c);
            e.mem.set_u32(thread + 0x40, 0x5555);
            e.mem.set_u32(thread + 0x3c, 1);
            e.set(this, BSAudioManager::pUpdateThread, thread);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ada0f0() {
    Diff::new(entry!(
        0x00ada0f0,
        audio::bsaudiomanager::bs_audio_manager_stop_audio_thread(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = queue_world(e);
        if c.word(0) != 0 {
            let thread = e.mem.alloc(0x4c);
            e.mem.set_u32(thread + 0x40, 0x5555);
            e.mem.set_u32(thread + 0x3c, 1);
            e.set(this, BSAudioManager::pUpdateThread, thread);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ada1d0() {
    Diff::new(entry!(
        0x00ada1d0,
        audio::bsaudiomanager::bs_audio_manager_update(Ptr<BSAudioManager>, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let n = c.word(0);
        e.set(this, BSAudioManager::bPrecacheCompleted, bit(n, 0) != 0);
        e.mem.set_u8(AUDIO_OBJECT + 6, bit(n, 1));
        e.mem.set_u8(AUDIO_OBJECT + 4, 0);
        vec![this.addr(), 0xdead]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00ada330() {
    Diff::new(entry!(
        0x00ada330,
        audio::bsaudiomanager::bs_audio_manager_synch_voice_states(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        match c.word(0) {
            1 => {
                map_set_record(e, this.addr() + 0x64, 5, 5, 1);
                map_set_record(e, this.addr() + 0x74, 5, 5, 1);
            }
            2 => {
                map_set_record(e, this.addr() + 0x74, 6, 0, 0);
            }
            3 => {
                map_set_record(e, this.addr() + 0x64, 5, 5, 1);
                map_set_record(e, this.addr() + 0x74, 5, 5, 1);
                map_set_record(e, this.addr() + 0x74, 6, 0, 0);
            }
            _ => {}
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adac30() {
    Diff::new(entry!(
        0x00adac30,
        audio::bsaudiomanager::fn_00adac30(Ptr<BSAudioManager>, f32, u32) -> f32
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::F32,
        Input::Of(&[
            0,
            8,
            4,
            0x800,
            0x10_0000,
            0x80_0000,
            0x80_0008,
            0x10_0804,
            0xffff_ffff,
        ]),
    ])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        for (index, offset) in [0x140u32, 0x144, 0x148, 0x14c, 0x150, 0x154]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(this.addr() + offset, 0.5 + index as f32);
        }
        for (index, offset) in [0x158u32, 0x15c, 0x160, 0x164, 0x168, 0x16c]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(this.addr() + offset, 0.25 + index as f32);
        }
        e.mem.set_f32(MASTER_VOLUME_MULT, 1.5);
        vec![this.addr(), c.f32(0).to_bits(), c.word(1)]
    })
    .float_sweep(64)
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// SetVoiceState.

#[test]
fn bsaudiomanager_00ada5d0() {
    Diff::new(entry!(
        0x00ada5d0,
        audio::bsaudiomanager::bs_audio_manager_set_voice_state(Ptr<BSAudioManager>, u32, Ptr)
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 0x100]),
    ])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let has_sound = c.word(0) != 0;
        let debug = c.word(1) != 0;
        let existing = c.word(2) != 0;
        let type_flags = c.word(3);
        e.mem.set_u8(DEBUG_INFORMATION_SETTING, debug as u8);
        set_context(e, 0x5);
        let id = 0x42;
        if existing {
            map_set_record(e, this.addr() + 0x74, id, id, 0);
        }
        let sound = if has_sound {
            let sound = sound_object(e, type_flags, 0);
            e.mem.set_u32(sound + 0x14, 0x999); // duration
            e.mem.set_u32(sound + 0x04, 0x1234); // id
            e.mem.set_u32(sound + 0x150, 0x7f80_0000); // an infinite distance
            e.mem.set_u32(sound + 0x140, c.word(3)); // min distance bits
            e.mem.set_u32(sound + 0x13c, 0x3f80_0000); // max distance
            e.mem.set_u16(sound + 0x18, 0x1234);
            e.mem.set_u16(sound + 0x1c, 0x5678);
            e.mem.set_u16(sound + 0x1e, 0x9abc);
            sound
        } else {
            0
        };
        e.mem.set_f64(0x010a_3470, 3.4028235e37); // the huge distance limit
        e.mem.set_f32(0x0101_2054, -1.0);
        vec![this.addr(), id, sound]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Precache and the load queue.

#[test]
fn bsaudiomanager_00add570() {
    Diff::new(entry!(
        0x00add570,
        audio::bsaudiomanager::bs_audio_manager_precache(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let enabled = c.word(0) != 0;
        let callback_answers = c.word(1) != 0;
        let flags = c.word(2);
        e.mem.set_u8(AUDIO_OBJECT + 4, enabled as u8);
        let name = e.mem.alloc(0x20);
        e.mem.set_cstr(name, b"sound\\name.wav");
        precache_audio(e, this.addr(), callback_answers);
        vec![this.addr(), name, flags]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00add630() {
    Diff::new(entry!(
        0x00add630,
        audio::bsaudiomanager::bs_audio_manager_precache_ov2(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let enabled = c.word(0) != 0;
        let callback_answers = c.word(1) != 0;
        let flags = c.word(2);
        e.mem.set_u8(AUDIO_OBJECT + 4, enabled as u8);
        precache_audio(e, this.addr(), callback_answers);
        vec![this.addr(), 0x1234, flags]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00add6f0() {
    Diff::new(entry!(
        0x00add6f0,
        audio::bsaudiomanager::bs_audio_manager_precache_ov3(Ptr<BSAudioManager>, u32, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let shape = c.word(0);
        e.mem.set_u8(AUDIO_OBJECT + 4, u8::from(shape != 0));
        precache_audio(e, this.addr(), shape & 1 != 0);
        if shape & 2 != 0 {
            // A cached sound with the name's hash.
            let cached = sound_object(e, 0, 0);
            e.mem.set_u32(cached + 0x144, 0x20 + 1);
            list_append(e, this.addr() + 0x94, cached);
        }
        let name = if c.word(1) == 0 {
            0
        } else {
            let name = e.mem.alloc(0x20);
            e.mem.set_cstr(name, b"sound\\name.wav");
            name
        };
        vec![this.addr(), name, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

/// The audio object's callbacks for the precache tests: the name and id callbacks fill the
/// buffer and answer `answers`; the settings, loop-point and create-sound slots exist.
fn precache_audio(e: &mut Engine, manager: u32, answers: bool) {
    let audio = AUDIO_OBJECT;
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x10, 0x00ff_2200); // get loop point callback
    e.mem.set_u32(vtable + 0x14, 0x00ff_2204); // create new game sound
    e.mem.set_u32(vtable + 0x18, 0x00ff_2208); // fix sound path
    e.mem.set_u32(audio, vtable);
    e.mem.set_u32(audio + 0x24, 0x00ff_2210); // name callback
    e.mem.set_u32(audio + 0x20, 0x00ff_2214); // id callback
    e.mem.set_u32(audio + 0x2c, 0x00ff_2218); // settings callback
    e.register(0x00ff_2200, |_, _| ret(0)); // no loop-point callback
    e.register(0x00ff_2204, |e, _| {
        let sound = e.mem.alloc(0x200);
        install_vtable(e, sound, &[(0x00, SLOT_DESTRUCTOR), (0x2c, SLOT_COPY)]);
        ret(sound)
    });
    e.register(0x00ff_2208, |e, a| {
        // fix the path: append a suffix in place
        let text = e.mem.cstr(a[0]);
        let mut fixed = text;
        fixed.extend_from_slice(b".fixed");
        e.mem.set_cstr(a[0], &fixed);
        Ret::default()
    });
    e.mem.set_u32(PRECACHE_ANSWER, u32::from(answers));
    for address in [0x00ff_2210u32, 0x00ff_2214] {
        e.register(address, |e, a| {
            // the callback: name, buffer, flags slot, extra slot
            e.mem.set_cstr(a[1], b"callback\\path.wav");
            e.mem.set_u32(a[2], e.mem.u32(a[2]) | 0x40);
            e.mem.set_u32(a[3], 0x99);
            ret(e.mem.u32(PRECACHE_ANSWER))
        });
    }
    e.register(0x00ff_2218, |e, a| {
        e.mem.set_u32(a[2], 0x1234);
        Ret::default()
    });
    let _ = manager;
}

#[test]
fn bsaudiomanager_00add960() {
    Diff::new(entry!(
        0x00add960,
        audio::bsaudiomanager::fn_00add960(Ptr<BSAudioManager>, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let shape = c.word(0);
        e.mem.set_u8(AUDIO_OBJECT + 4, u8::from(shape & 1 != 0));
        let sound = sound_object(e, shape & 2, 0);
        e.mem.set_u8(sound + 0x36, u8::from(shape & 4 != 0));
        e.mem.set_u32(sound + 0x144, 0x55);
        e.mem.set_u32(sound + 0x148, 0x66);
        if shape & 2 != 0 {
            // A cached sound with the same hash.
            let cached = sound_object(e, 0, 0);
            e.mem.set_u32(cached + 0x144, 0x55);
            list_append(e, this.addr() + 0x94, cached);
        }
        if shape == 5 {
            // A queued task for a sound with the same hashes.
            let task = e.mem.alloc(0x38);
            let loading = sound_object(e, 0, 0);
            e.mem.set_u32(loading + 0x144, 0x55);
            e.mem.set_u32(loading + 0x148, 0x66);
            e.mem.set_u32(task + 0x30, loading);
            list_append(e, this.addr() + 0x124, task);
        }
        // The load queue object's vtable, slot 0x48.
        let queue = e.mem.alloc(0x50);
        install_vtable(e, queue, &[(0x48, SLOT_UPDATE)]);
        e.mem.set_u32(LOAD_QUEUE, queue);
        vec![this.addr(), sound]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The cache.

#[test]
fn bsaudiomanager_00adcd80() {
    Diff::new(entry!(
        0x00adcd80,
        audio::bsaudiomanager::fn_00adcd80(Ptr<BSAudioManager>, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 8, 12]), Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        precache_audio(e, this.addr(), false);
        let shape = c.word(0);
        e.mem.set_u8(CACHE_SETTING, u8::from(shape & 1 == 0));
        e.mem.set_u32(CACHE_SIZE_SETTING, 1);
        e.mem.set_u32(MAX_SOUND_SIZE_SETTING, 2);
        let sound = sound_object(e, shape & 2, 0);
        // A size between the 1 KB and the 2 KB limit of `iMaxSizeForCachedSound` = 2.
        e.mem
            .set_u32(sound + 0x14c, if shape & 8 != 0 { 0x600 } else { 0x300 });
        e.mem.set_u32(sound + 0x144, 0x77);
        // cached sounds: a normal one and a protected one
        let cached = sound_object(e, 0x2_0000, 0);
        e.mem.set_u32(cached + 0x14c, 0x200);
        e.mem.set_u32(cached + 0x144, 0x78);
        list_append(e, this.addr() + 0x94, cached);
        let protected = sound_object(e, 0x2000_0000, 0);
        e.mem.set_u32(protected + 0x14c, 0x200);
        e.mem.set_u32(protected + 0x144, 0x79);
        list_append(e, this.addr() + 0x94, protected);
        e.set(this, BSAudioManager::iCurrentCachSize, 0x400);
        if shape == 4 {
            // The sound's own hash is cached already.
            let cached = sound_object(e, 0, 0);
            e.mem.set_u32(cached + 0x144, 0x77);
            list_append(e, this.addr() + 0x94, cached);
        }
        if c.word(1) == 0 {
            vec![this.addr(), 0]
        } else {
            vec![this.addr(), sound]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00add1e0() {
    Diff::new(entry!(
        0x00add1e0,
        audio::bsaudiomanager::fn_00add1e0(Ptr<BSAudioManager>, u32, u32, u32) -> u32
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::Of(&[0, 0x10]),
        Input::Of(&[0, 0x20]),
        Input::Word,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        precache_audio(e, this.addr(), false);
        let sound_hash = c.word(0);
        let directory_hash = c.word(1);
        let shape = c.word(3);
        let a = sound_object(e, 0, 0);
        e.mem.set_u32(a + 0x144, sound_hash);
        e.mem.set_u32(a + 0x148, directory_hash);
        let b = sound_object(e, 0x2000_0000, 0);
        e.mem.set_u32(b + 0x144, 0x99);
        e.mem.set_u32(b + 0x148, directory_hash);
        let d = sound_object(e, 0, 0);
        e.mem.set_u32(d + 0x144, 0x98);
        e.mem.set_u32(d + 0x148, directory_hash);
        for item in [a, b, d] {
            if shape != 0 {
                list_append(e, this.addr() + 0x94, item);
            } else {
                list_append(e, this.addr() + 0x94, item);
            }
        }
        // _rand: a state word so the draws differ
        e.mem.set_u32(0x0300_0010, 1 + shape);
        vec![this.addr(), sound_hash, directory_hash, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00add480() {
    Diff::new(entry!(
        0x00add480,
        audio::bsaudiomanager::bs_audio_manager_is_in_cache(Ptr<BSAudioManager>, u32, u8) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 0x44, 0x55, 0x66]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let a = sound_object(e, 0, 0);
        e.mem.set_u32(a + 0x144, 0x44);
        e.mem.set_u32(a + 0x148, 0x55);
        let b = sound_object(e, 0, 0);
        e.mem.set_u32(b + 0x144, 0);
        e.mem.set_u32(b + 0x148, 0x66);
        list_append(e, this.addr() + 0x94, a);
        list_append(e, this.addr() + 0x94, b);
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Process and the sound update.

#[test]
fn bsaudiomanager_00addc00() {
    Diff::new(entry!(
        0x00addc00,
        audio::bsaudiomanager::bs_audio_manager_process(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        if c.word(0) != 0 {
            e.register(0x00fd_f1b0, |_, _| ret(1));
        } else {
            e.register(0x00fd_f1b0, |_, _| ret(0));
        }
        let audio = AUDIO_OBJECT;
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x00ff_2300);
        e.mem.set_u32(audio, vtable);
        e.register(0x00ff_2300, |_, _| Ret::default());
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00addc70() {
    Diff::new(entry!(
        0x00addc70,
        audio::bsaudiomanager::bs_audio_manager_process_messages(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    // ProcessMessage is a translation: it runs on both sides.
    .translation_calls_plainly(&[0x00ad_f080])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        let shape = c.word(0);
        let list = this.addr() + 0x18; // the processing index is 1
        if shape & 1 != 0 {
            // A message of a kind with no case: ProcessMessage does nothing much.
            let first = e.mem.alloc(0x20);
            e.mem.set_u32(first, 0x99);
            list_append(e, list, first);
        }
        if shape & 2 != 0 {
            // A suspend message from the audio thread: the loop stops after it.
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second, 53);
            list_append(e, list, second);
            e.mem.set_u8(AUDIO_OBJECT + 6, 1);
            e.set(this, BSAudioManager::dwAudioThreadID, AUDIO_THREAD_ID);
            let thread = e.mem.alloc(0x4c);
            e.set(this, BSAudioManager::pUpdateThread, thread);
        }
        if shape & 4 != 0 {
            // A list with a count but no head: cleared.
            e.mem.set_u32(list + 8, 3);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adddd0() {
    Diff::new(entry!(
        0x00adddd0,
        audio::bsaudiomanager::fn_00adddd0(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    // The moving-reference getter and the moving sounds are translations: both sides run them.
    .translation_calls_plainly(&[0x00ae_7ee0, 0x00ae_7e60])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0, 0x901, 0x10001, 0x2010, 0x2810, 0x10, 0x800]),
        Input::Of(&[0, 0x100, 0x111, 0x2000_0000, 0x2000_0100]),
    ])
    .setup(|e, c| {
        let this = queue_world(e);
        let shape = c.word(0);
        let state_flags = c.word(1);
        let type_flags = c.word(2);
        // A listener whose position query and after-update exist.
        let listener = e.mem.alloc(0x40);
        install_vtable(e, listener, &[(0x0c, SLOT_UPDATE), (0x10, SLOT_UPDATE)]);
        e.mem.set_u32(AUDIO_OBJECT + 0x10, listener);
        e.mem.set_u8(AUDIO_OBJECT + 4, 0);
        // The time multiplier and the speed limits.
        e.mem.set_f32(TIME_MULTIPLIER, 1.25);
        e.mem.set_f64(0x0102_90b0, 0.25);
        install_vtable(e, this.addr() + 0x84, &[(0x04, MAP_HASH_STUB)]);
        e.mem.set_f32(0x0101_622c, 0.5);
        e.set(
            this,
            BSAudioManager::bIgnoreGlobalTimeMultiplier,
            shape & 1 != 0,
        );
        e.set(this, BSAudioManager::iDelayTimerDelta, 7);
        // One sound.
        let sound = sound_object(e, type_flags, state_flags);
        e.mem.set_u32(sound + 0x150, 0x4120_0000); // distance 10.0
        e.mem.set_u32(sound + 0x13c, 0x40a0_0000); // max distance 5.0
        e.mem
            .set_u32(sound + 0x160, if shape & 2 != 0 { 3 } else { 0 }); // cleanup delay
        e.mem.set_f32(sound + 0x1f8, 1.0); // its frequency
        e.mem.set_u32(sound + SOUND_BEHAVIOUR, shape & 4); // playing
        map_set(e, this.addr() + 0x54, 0x33, sound);
        // A queued message on the sound.
        if shape & 8 != 0 {
            let message = e.mem.alloc(0x20);
            e.mem.set_u32(message, 0x1e);
            list_append(e, sound + 0x18c, message);
        }
        // The moving reference list: one object.
        let object = e.mem.alloc(0x100);
        install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
        e.mem
            .set_u32(object + 4, if shape & 16 != 0 { 3 } else { 1 });
        e.mem.set_f32(object + 0x8c, 1.5);
        e.mem.set_f32(object + 0x90, 2.5);
        e.mem.set_f32(object + 0x94, 3.5);
        map_set(e, this.addr() + 0x84, 0x33, object);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adea90() {
    Diff::new(entry!(
        0x00adea90,
        audio::bsaudiomanager::fn_00adea90(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    // The moving-reference getter is a translation: both sides run it.
    .translation_calls_plainly(&[0x00ae_7ee0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let this = queue_world(e);
        let shape = c.word(0);
        if shape != 0 {
            let listener = e.mem.alloc(0x40);
            install_vtable(e, listener, &[(0x0c, SLOT_UPDATE)]);
            e.mem.set_u32(AUDIO_OBJECT + 0x10, listener);
        }
        // The moving references: an id to an object, when the shape says so.
        let object = if shape & 1 != 0 {
            let object = e.mem.alloc(0x100);
            install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
            e.mem
                .set_u32(object + 4, if shape & 2 != 0 { 3 } else { 1 });
            e.mem.set_f32(object + 0x8c, 1.5);
            e.mem.set_f32(object + 0x90, 2.5);
            e.mem.set_f32(object + 0x94, 3.5);
            object
        } else {
            0
        };
        map_set(e, this.addr() + 0x84, 0x33, object);
        install_vtable(e, this.addr() + 0x84, &[(0x04, MAP_HASH_STUB)]);
        // The sound of that id: playing, or type bit 0x20000, when the shape says so.
        if shape & 4 != 0 {
            let sound = sound_object(e, shape & 8, if shape & 4 != 0 { 0x2_0000 } else { 0 });
            e.mem.set_u32(sound + 0x04, 0x33);
            map_set(e, this.addr() + 0x54, 0x33, sound);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The queued-message wrappers.

#[test]
fn bsaudiomanager_00adb590() {
    Diff::new(entry!(
        0x00adb590,
        audio::bsaudiomanager::bs_audio_manager_pause(Ptr<BSAudioManager>, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(1));
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb610() {
    Diff::new(entry!(
        0x00adb610,
        audio::bsaudiomanager::bs_audio_manager_stop(Ptr<BSAudioManager>, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(1));
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb690() {
    Diff::new(entry!(
        0x00adb690,
        audio::bsaudiomanager::bs_audio_manager_stop_moving_sounds(
            Ptr<BSAudioManager>,
            u32,
            f32,
            u32,
        )
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        // A reference count of 0 lets the drops reach the destructor.
        let object = if c.word(0) != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object + 4, c.word(0) - 1);
            install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
            object
        } else {
            0
        };
        vec![this.addr(), object, c.f32(1).to_bits(), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb720() {
    Diff::new(entry!(
        0x00adb720,
        audio::bsaudiomanager::bs_audio_manager_set_static_attenuation(
            Ptr<BSAudioManager>,
            u32,
            u16,
        ) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 9999, 10000, 10001, 0xffff]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1) & 0xffff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb7c0() {
    Diff::new(entry!(
        0x00adb7c0,
        audio::bsaudiomanager::fn_00adb7c0(Ptr<BSAudioManager>, u32, f32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        vec![this.addr(), c.word(0), c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb850() {
    Diff::new(entry!(
        0x00adb850,
        audio::bsaudiomanager::bs_audio_manager_set_mod_frequency(
            Ptr<BSAudioManager>,
            u32,
            f32,
        ) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        vec![this.addr(), c.word(0), c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb8e0() {
    Diff::new(entry!(
        0x00adb8e0,
        audio::bsaudiomanager::fn_00adb8e0(Ptr<BSAudioManager>, u32, u8) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0xff]), Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb960() {
    Diff::new(entry!(
        0x00adb960,
        audio::bsaudiomanager::fn_00adb960(Ptr<BSAudioManager>, u32, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb970() {
    Diff::new(entry!(
        0x00adb970,
        audio::bsaudiomanager::bs_audio_manager_set_position(
            Ptr<BSAudioManager>,
            u32,
            f32,
            f32,
            f32,
        ) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::F32, Input::F32, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(4));
        vec![
            this.addr(),
            c.word(0),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adb9f0() {
    Diff::new(entry!(
        0x00adb9f0,
        audio::bsaudiomanager::fn_00adb9f0(Ptr<BSAudioManager>, u32, f32, f32, f32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::F32, Input::F32, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(4));
        vec![
            this.addr(),
            c.word(0),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adba70() {
    Diff::new(entry!(
        0x00adba70,
        audio::bsaudiomanager::bs_audio_manager_set_min_max(Ptr<BSAudioManager>, u32, f32, f32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::F32, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        vec![
            this.addr(),
            c.word(0),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adbb30() {
    Diff::new(entry!(
        0x00adbb30,
        audio::bsaudiomanager::fn_00adbb30(Ptr<BSAudioManager>, u32, u16, u16, u16, u16, u16)
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 50, 100, 101, 0xffff]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        let value = c.word(1) & 0xffff;
        vec![
            this.addr(),
            c.word(0),
            value,
            value.wrapping_add(1) & 0xffff,
            value.wrapping_add(2) & 0xffff,
            value.wrapping_add(3) & 0xffff,
            value.wrapping_add(4) & 0xffff,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adbec0() {
    Diff::new(entry!(
        0x00adbec0,
        audio::bsaudiomanager::fn_00adbec0(Ptr<BSAudioManager>, u32, u16)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0xffff]), Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1) & 0xffff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adbf40() {
    Diff::new(entry!(
        0x00adbf40,
        audio::bsaudiomanager::fn_00adbf40(Ptr<BSAudioManager>, u32, u32, u32, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        vec![this.addr(), c.word(0), c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adbf50() {
    Diff::new(entry!(
        0x00adbf50,
        audio::bsaudiomanager::bs_audio_manager_release(Ptr<BSAudioManager>, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(1));
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adbfd0() {
    Diff::new(entry!(
        0x00adbfd0,
        audio::bsaudiomanager::bs_audio_manager_set_completion_callback(
            Ptr<BSAudioManager>,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![this.addr(), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc050() {
    Diff::new(entry!(
        0x00adc050,
        audio::bsaudiomanager::fn_00adc050(Ptr<BSAudioManager>, u32, u32, u32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![this.addr(), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc0d0() {
    Diff::new(entry!(
        0x00adc0d0,
        audio::bsaudiomanager::bs_audio_manager_set_volume(Ptr<BSAudioManager>, u32, f32) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        vec![this.addr(), c.word(0), c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc160() {
    Diff::new(entry!(
        0x00adc160,
        audio::bsaudiomanager::bs_audio_manager_volume_changed(Ptr<BSAudioManager>)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(0));
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc1e0() {
    Diff::new(entry!(
        0x00adc1e0,
        audio::bsaudiomanager::bs_audio_manager_set_object_to_follow(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        // A reference count of 0 lets the drops reach the destructor.
        let object = if c.word(1) != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object + 4, c.word(1) - 1);
            install_vtable(e, object, &[(4, SLOT_DESTRUCTOR)]);
            object
        } else {
            0
        };
        vec![this.addr(), c.word(0), object]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc260() {
    Diff::new(entry!(
        0x00adc260,
        audio::bsaudiomanager::fn_00adc260(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc2e0() {
    Diff::new(entry!(
        0x00adc2e0,
        audio::bsaudiomanager::fn_00adc2e0(Ptr<BSAudioManager>, u32, u8)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0xff]), Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc360() {
    Diff::new(entry!(
        0x00adc360,
        audio::bsaudiomanager::bs_audio_manager_set_synch_start_time(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc3e0() {
    Diff::new(entry!(
        0x00adc3e0,
        audio::bsaudiomanager::fn_00adc3e0(Ptr<BSAudioManager>, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(1));
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc460() {
    Diff::new(entry!(
        0x00adc460,
        audio::bsaudiomanager::bs_audio_manager_set_priority(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc4e0() {
    Diff::new(entry!(
        0x00adc4e0,
        audio::bsaudiomanager::fn_00adc4e0(Ptr<BSAudioManager>, u32, u8, u8)
    ))
    .family(&audio::AUDIO)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 0xff]),
        Input::Of(&[0, 1, 0xff]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![this.addr(), c.word(0), c.word(1) & 0xff, c.word(2) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc560() {
    Diff::new(entry!(
        0x00adc560,
        audio::bsaudiomanager::bs_audio_manager_fade_out(Ptr<BSAudioManager>, u32, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![this.addr(), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adc5f0() {
    Diff::new(entry!(
        0x00adc5f0,
        audio::bsaudiomanager::fn_00adc5f0(Ptr<BSAudioManager>, u32, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![this.addr(), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Mute and kill.

#[test]
fn bsaudiomanager_00adca20() {
    Diff::new(entry!(
        0x00adca20,
        audio::bsaudiomanager::bs_audio_manager_mute_all_of_type(
            Ptr<BSAudioManager>,
            u32,
            u32,
            u32,
        )
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![this.addr(), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adcaa0() {
    Diff::new(entry!(
        0x00adcaa0,
        audio::bsaudiomanager::fn_00adcaa0(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adcb20() {
    Diff::new(entry!(
        0x00adcb20,
        audio::bsaudiomanager::fn_00adcb20(Ptr<BSAudioManager>, u32, u8)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adcc10() {
    Diff::new(entry!(
        0x00adcc10,
        audio::bsaudiomanager::fn_00adcc10(Ptr<BSAudioManager>, u32, u8)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adcd00() {
    Diff::new(entry!(
        0x00adcd00,
        audio::bsaudiomanager::bs_audio_manager_kill_all_of_type(Ptr<BSAudioManager>, u32, u32)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(2));
        vec![this.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The listener.

#[test]
fn bsaudiomanager_00adef80() {
    Diff::new(entry!(
        0x00adef80,
        audio::bsaudiomanager::bs_audio_manager_position_listener(
            Ptr<BSAudioManager>,
            f32,
            f32,
            f32,
        )
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::Flag])
    .setup(|e, c| {
        let this = queued(e, c.word(3));
        vec![
            this.addr(),
            c.f32(0).to_bits(),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudiomanager_00adeff0() {
    Diff::new(entry!(
        0x00adeff0,
        audio::bsaudiomanager::bs_audio_manager_set_listener_underwater(Ptr<BSAudioManager>, u8)
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = manager(e);
        e.mem.set_u8(this.addr() + 0x175, c.word(1) as u8);
        vec![this.addr(), c.word(0) & 0xff]
    })
    .run()
    .assert_same();
}
