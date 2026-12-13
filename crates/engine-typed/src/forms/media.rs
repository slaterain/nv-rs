//! The media classes: `MediaLocationController` (`run_00595310`), `MediaSet` and
//! `TESAmmoEffect` (`run_005963d0`, `run_00599550`).
//!
//! `MediaLocationController` keeps six form lists and picks from them by the player's distance
//! ratio and the faction reaction; `MediaSet` runs the tracks of the current music type;
//! `TESAmmoEffect` is a form whose 0xC-byte data block applies an ammo effect's operation and
//! amount.
//!
//! **Native.** Everything here is the exe's code written out: the one-line getters and setters,
//! the constructors and destructors (their `TESForm` parts and the other families' members as
//! typed calls), the record readers and writers, the copy and compare, and the per-frame logic of
//! the music and media runs. Calls into the leaves go through `typed_call!`; calls into other
//! families' members too (the scene's list clear, the C runtime's allocator, the forms' chunk
//! functions); everything else by address, as the translation has it.
//!
//! **Which thread.** Main (the media runs update music on the main thread; the loaders read and
//! write the forms on their own threads). Floats: the x87 helpers (`x87_load32`, `x87_m32`,
//! `x87_mul`, `x87_add`, `x87_sub`, `x87_store32`) wherever the exe computes in x87, the same
//! maths the translation does.

use super::{tesform, FAMILY};
use crate::{crt, pathing, scene};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine, Ptr};

/// The player character pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The pointer at `011dea10` the track bounds are read on.
const OWNER_POINTER: u32 = 0x011d_ea10;
/// The controller `00595600` last ran for (cleared when its ratio passes 1.0).
const LAST_CONTROLLER: u32 = 0x011d_d374;
/// A word that, when non-zero, keeps `00595600` from picking the list at `+0xb0`.
const BLOCK_LAST_LIST: u32 = 0x011d_d378;
/// The `float` 1000.0 at `01013974`.
const RATIO_START: u32 = 0x0101_3974;
/// The `double` 100.0 at `01017a40`.
const RATIO_LIMIT: u32 = 0x0101_7a40;
/// The `double` 1000.0 at `01017b70`.
const THOUSAND: u32 = 0x0101_7b70;
/// The `double` 1.0 at `01012070`.
const ONE: u32 = 0x0101_2070;
/// The `double` 2.0 at `01011590`.
const TWO: u32 = 0x0101_1590;
/// The `double` 0.09375 at `01034200`.
const SCALE: u32 = 0x0103_4200;
/// The `double` 6.0 at `01034208`.
const DIVISOR: u32 = 0x0103_4208;
/// The four cached `float`s of the level getters.
const CACHED_LEVEL: u32 = 0x011c_a9e8;
/// The time (milliseconds) before which the music type does not start a new track.
const NEXT_TRACK_TIME: u32 = 0x011d_d37c;
/// The time `00597990`'s mode 3 compares with.
const MEDIA_SET_TIME: u32 = 0x011c_a9fc;

/// The high byte of the x87 status word after `FCOM st0, operand`.
fn fcom(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 < operand {
        0x01
    } else if st0 == operand {
        0x40
    } else {
        0x00
    }
}

/// The parity flag after `TEST AH, mask` (set when the masked byte has an even number of 1 bits).
fn parity_even(status: u8, mask: u8) -> bool {
    (status & mask).count_ones() % 2 == 0
}

/// `FISTP qword` with the rounding mode set to truncate: the low word, 0 for NaN and values out
/// of range (the integer indefinite's low word).
fn fistp_truncate_low(value: f64) -> u32 {
    u32::try_from(engine_core::x87::fistp_chop64(value) & 0xffff_ffff).unwrap_or(0)
}

// Typed from 00595310
/// `MediaLocationController`'s constructor: the base and component constructors by address, the
/// vtables, the six lists at +0x88..+0xb0 made and cleared, the form type 0x70, the fields set to
/// their start values and the two floats at `01026994` and `010340a4` copied in. Answers `this`.
pub fn controller_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.call(0x0040_2d00, &args![base + 0x18]);
    e.mem.set_u32(base, 0x0103_40c4);
    e.mem.set_u32(base + 0x18, 0x0103_40ac);
    e.call(0x0040_2d00, &args![base + 0x54]);
    for offset in CONTROLLER_LISTS {
        // The empty list's two words, `0096a2d0` done in place.
        e.mem.set_u32(base + offset, 0);
        e.mem.set_u32(base + offset + 4, 0);
    }
    e.call(0x004f_15a0, &args![this, 0x70u32]);
    e.mem.set_u32(base + 0x6c, 0x4);
    let f1 = e.global::<f32>(0x0102_6994);
    e.mem.set_f32(base + 0x70, f1);
    let f2 = e.global::<f32>(0x0103_40a4);
    e.mem.set_f32(base + 0x74, f2);
    e.mem.set_f32(base + 0x7c, 0.0);
    e.mem.set_u32(base + 0x80, 0x40);
    e.mem.set_u32(base + 0x84, 0x150);
    for offset in CONTROLLER_LISTS {
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, Ptr::new(base + offset))
        );
    }
    e.mem.set_u32(base + 0x60, 0x0);
    e.mem.set_u32(base + 0x64, 0x1);
    e.mem.set_u32(base + 0x68, 0x0);
    e.mem.set_u32(base + 0x24, 0x0);
    e.mem.set_u32(base + 0x28, 0x0);
    e.mem.set_u32(base + 0x2c, 0x0);
    e.mem.set_u32(base + 0x30, 0x0);
    for offset in [0x35u32, 0x36, 0x37, 0x38, 0x4c] {
        e.mem.set_u8(base + offset, 0x0);
    }
    e.mem.set_u32(base + 0x50, 0x0);
    e.mem.set_u32(base + 0x40, 0x0);
    e.mem.set_u32(base + 0x44, 0x0);
    e.mem.set_u32(base + 0x48, 0x1);
    this
}

/// The six form lists of the location controller (+0x88 .. +0xB0).
const CONTROLLER_LISTS: [u32; 6] = [0x88, 0x90, 0x98, 0xa0, 0xa8, 0xb0];

// Typed from 00595530
/// `MediaLocationController`'s deleting destructor: the destructor `005960a0`, then the block
/// freed through `00401030` when bit 0 of `flags` is set. Answers `this`.
pub fn controller_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0059_60a0, controller_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

/// `00595560`'s address: the list pick, which JIP LN NVSE's G113 replaces
/// (`overridable.tsv`), so it is called with `e.call` and stays a translation.
const PICK_MEDIA_SET: u32 = 0x0059_5560;

/// Drops the current entry: `00595cb0` on `+0x50` when it is set, then `+0x50` = 0.
fn drop_current(e: &mut Engine, this: Ptr) {
    let current = e.mem.u32(this.addr() + 0x50);
    if current != 0 {
        typed_call!(FAMILY, 0x0059_5cb0, clear_entry(e, Ptr::new(current)));
    }
    e.mem.set_u32(this.addr() + 0x50, 0);
}

/// Picks a list by kind: `pick_media_set` on the list at the offset the jump table gives the
/// kind, stored at `+0x50`; a kind past the table leaves `+0x50` alone.
fn pick_for_kind(e: &mut Engine, this: Ptr, kind: u32, table: &[u32]) {
    if let Some(&offset) = table.get(kind as usize) {
        let picked = e
            .call(PICK_MEDIA_SET, &args![this, this.addr() + offset])
            .u32();
        e.mem.set_u32(this.addr() + 0x50, picked);
    }
}

// Typed from 00595600
/// Per-update step of `MediaLocationController`; `flag` is stored at +0x36 and handed to
/// `00597990`. Returns the byte at +0x34 (or 0 on the two early exits).
pub fn controller_update(e: &mut Engine, this: Ptr, flag: u8) -> u8 {
    let base = this.addr();
    let player = e.global::<u32>(PLAYER_POINTER);
    if player == 0 {
        let slot = e.call(0x0096_9930, &args![player]).u32();
        if slot != 0 {
            let slot = e.call(0x0096_9930, &args![player]).u32();
            if e.mem.u32(slot) != 0 {
                return 0;
            }
        }
    }
    if e.global::<u32>(LAST_CONTROLLER) != base {
        drop_current(e, this);
    }
    e.set_global(LAST_CONTROLLER, base);
    let audio = e.call(0x0045_3a70, &args![]).u32();
    let now = e.call(0x0063_d040, &args![audio]).u32();
    if e.mem.u8(base + 0x34) == 0 {
        drop_current(e, this);
    }
    let faction = e.mem.u32(base + 0x60);
    let mut kind = if faction != 0 {
        let default_object = e.call(0x0058_db10, &args![6u32]).u32();
        match faction_reaction_seam(e, faction, default_object) {
            Some(reaction) => reaction,
            None => e.call(0x005f_d3b0, &args![faction, default_object]).u32(),
        }
    } else {
        0
    };

    let slot = e.call(0x0096_9930, &args![player]).u32();
    let near = e.mem.u32(slot);
    let radius = e.call(0x0056_8cb0, &args![near]).f32();
    let radius_squared = crate::native::to_float(f64::from(radius) * f64::from(radius));
    let distance_squared = e.with_stack(0x18, |e, points| {
        let near_point = points.addr();
        let difference = points.addr() + 0xc;
        let position = e.vcall(near, 0x1f4, &args![]).u32();
        for i in 0..3 {
            let w = e.mem.u32(position + 4 * i);
            e.mem.set_u32(near_point + 4 * i, w);
        }
        let player_position = e.vcall(player, 0x1f4, &args![]).u32();
        e.call(0x0043_9ef0, &args![near_point, difference, player_position]);
        typed_call!(
            pathing::FAMILY,
            0x0059_5c80,
            pathing::point::length_xy_squared(e, Ptr::new(difference))
        )
    });
    let mut ratio = x87_quiet(e.global::<f32>(RATIO_START));
    if fcom(f64::from(radius_squared), f64::from(distance_squared)) & 0x01 == 0 {
        ratio = crate::native::to_float(f64::from(distance_squared) / f64::from(radius_squared));
    }

    let mut node = typed_call!(FAMILY, 0x0059_5d10, media_list(e, Ptr::new(player)));
    let mut counted_members = false;
    let had_members = e.mem.u32(base + 0x44) != 0;
    e.mem.set_u32(base + 0x44, 0);
    e.mem.set_u32(base + 0x40, 0);
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if entry != 0 && e.mem.u32(entry) != 0 {
            let faction = e.mem.u32(base + 0x60);
            let member = e.mem.u32(entry);
            if faction != 0 && e.call(0x008b_8e90, &args![member, faction]).bool() {
                let count = e.mem.u32(base + 0x44);
                e.mem.set_u32(base + 0x44, count.wrapping_add(1));
                counted_members = true;
                if e.mem.u8(entry + 4) != 0 {
                    kind = 1;
                }
            }
            if e.mem.u8(entry + 4) != 0 {
                let count = e.mem.u32(base + 0x40);
                e.mem.set_u32(base + 0x40, count.wrapping_add(1));
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    let mut members_changed = had_members != (e.mem.u32(base + 0x44) != 0);
    let stored_media = e.mem.u8(base + 0x37);
    let media_changed =
        stored_media != u8::from(typed_call!(FAMILY, 0x0059_5d30, media_matches(e, this)));
    let kind_changed = e.mem.u32(base + 0x48) != kind;
    if kind == typed_call!(FAMILY, 0x0059_5cf0, low_four_bits(e, this)) {
        members_changed = false;
    }
    e.mem.set_u8(base + 0x36, flag);
    let any_flagged = e.mem.u32(base + 0x40) != 0;
    e.mem.set_u8(base + 0x35, u8::from(any_flagged));
    let media = typed_call!(FAMILY, 0x0059_5d30, media_matches(e, this));
    e.mem.set_u8(base + 0x37, u8::from(media));
    e.mem.set_u32(base + 0x48, kind);
    e.mem.set_f32(base + 0x3c, x87_quiet(ratio));

    let limit = e.global::<f64>(RATIO_LIMIT);
    let below_limit = |value: f32| !parity_even(fcom(f64::from(value), limit), 0x05);
    if below_limit(e.mem.f32(base + 0x3c))
        && e.mem.u32(base + 0x24) > now
        && e.mem.u8(base + 0x34) == 0
    {
        return 0;
    }
    e.mem.set_u8(base + 0x34, 0);
    let current = e.mem.u32(base + 0x50);
    if current != 0 {
        let busy = typed_call!(
            FAMILY,
            0x0059_7990,
            run_media_set(e, Ptr::new(current), now, flag, this.addr())
        );
        e.mem.set_u8(base + 0x34, busy);
    }
    if media_changed || kind_changed || members_changed {
        drop_current(e, this);
    }
    if e.mem.u8(base + 0x34) == 0 && below_limit(ratio) {
        if e.mem.u32(base + 0x50) != 0 {
            drop_current(e, this);
        }
        if e.mem.u32(base + 0x50) == 0 {
            if counted_members {
                pick_for_kind(e, this, kind, &[0x88, 0xa0, 0x90, 0x98]);
            } else {
                let selected = typed_call!(FAMILY, 0x0059_5cf0, low_four_bits(e, this));
                pick_for_kind(e, this, selected, &[0x88, 0xa0, 0x90, 0x98, 0xa8]);
            }
        }
    }
    let current = e.mem.u32(base + 0x50);
    let replace = current == 0 || {
        let location = e.call(0x0080_41a0, &args![current]).u32();
        location != 0 && e.call(0x0080_41a0, &args![current]).u32() != 2
    };
    if replace && below_limit(e.mem.f32(base + 0x3c)) && flag != 0 {
        if e.mem.u32(base + 0x50) != 0 {
            drop_current(e, this);
        }
        if e.global::<u32>(BLOCK_LAST_LIST) == 0 {
            let picked = e.call(PICK_MEDIA_SET, &args![this, base + 0xb0]).u32();
            e.mem.set_u32(base + 0x50, picked);
        }
    }
    let current = e.mem.u32(base + 0x50);
    if e.mem.u8(base + 0x34) == 0 && current != 0 {
        let busy = typed_call!(
            FAMILY,
            0x0059_7990,
            run_media_set(e, Ptr::new(current), now, flag, this.addr())
        );
        e.mem.set_u8(base + 0x34, busy);
    }
    if e.mem.u8(base + 0x34) != 0 {
        let delay = f64::from(e.mem.f32(base + 0x7c)) * e.global::<f64>(THOUSAND);
        let until = f64::from(now) + delay;
        e.mem.set_u32(base + 0x24, fistp_truncate_low(until));
    }
    if e.mem.u8(base + 0x34) == 0
        && fcom(f64::from(e.mem.f32(base + 0x3c)), e.global::<f64>(ONE)) & 0x41 == 0
    {
        e.set_global(LAST_CONTROLLER, 0u32);
    }
    e.mem.u8(base + 0x34)
}

/// The call of `005fd3b0` at `0x5956BC` (JIP LN NVSE's G110, a fix row, calls its reaction
/// hook there): the seam's answer with the faction and the other form, when the row's bit is set.
#[inline]
fn faction_reaction_seam(e: &mut Engine, faction: u32, other: u32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        return e.site(0x0059_56bc, &[faction, other]);
    }
    None
}

// Typed from 00595cb0
/// Clears the bytes +0x30..+0x34 and the word +0x28 of an entry.
pub fn clear_entry(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base + 0x30, 0);
    e.mem.set_u32(base + 0x28, 0);
    e.mem.set_u8(base + 0x31, 0);
    e.mem.set_u8(base + 0x32, 0);
    e.mem.set_u8(base + 0x33, 0);
    e.mem.set_u8(base + 0x34, 0);
}

// Typed from 00595cf0
/// The low four bits of the word at +0x6c.
pub fn low_four_bits(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x6c) & 0xf
}

// Typed from 00595d10
/// The word at +0xd48.
pub fn media_list(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xd48)
}

// Typed from 00595d30
/// Whether `00966a20`'s float on the owner's object lies between the track's low and high bounds.
pub fn media_matches(e: &mut Engine, this: Ptr) -> bool {
    let owner = e.global::<u32>(OWNER_POINTER);
    let target = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner));
    if bit_six(e, this) {
        if target == 0 {
            return true;
        }
        let two = e.global::<f64>(TWO);
        let first = f64::from(typed_call!(
            FAMILY,
            0x0059_5ea0,
            level_0(e, Ptr::new(target))
        ));
        let second = f64::from(typed_call!(
            FAMILY,
            0x0059_5f50,
            level_1(e, Ptr::new(target))
        ));
        let low = (second + first) / two;
        let value = e.call(0x0096_6a20, &args![target]).f64();
        if fcom(value, low) & 0x01 != 0 {
            return false;
        }
        let value = e.call(0x0096_6a20, &args![target]).f64();
        let third = f64::from(typed_call!(
            FAMILY,
            0x0059_5fc0,
            level_2(e, Ptr::new(target))
        ));
        let fourth = f64::from(typed_call!(
            FAMILY,
            0x0059_6030,
            level_3(e, Ptr::new(target))
        ));
        let high = (fourth + third) / two;
        fcom(high, value) & 0x01 == 0
    } else {
        if target == 0 {
            return true;
        }
        let scale = e.global::<f64>(SCALE);
        let low = f64::from(e.mem.u32(this.addr() + 0x80)) * scale;
        let value = e.call(0x0096_6a20, &args![target]).f64();
        if fcom(value, low) & 0x01 != 0 {
            return false;
        }
        let value = e.call(0x0096_6a20, &args![target]).f64();
        let high = f64::from(e.mem.u32(this.addr() + 0x84)) * scale;
        fcom(high, value) & 0x01 == 0
    }
}

// Typed from 00595e80
/// Bit 6 of the word at +0x6c.
pub fn bit_six(e: &mut Engine, this: Ptr) -> bool {
    (e.mem.u32(this.addr() + 0x6c) >> 6) & 1 != 0
}

/// The shared body of the four level getters: when bit `dirty` of +0x118 is set and +0xc is
/// non-null, the cached float at `cache` becomes `00595f10(+0xc, index) / 6.0` and the bit is
/// cleared. Answers the cached float.
fn cached_level(e: &mut Engine, this: Ptr, dirty: u32, index: i32, cache: u32) -> f32 {
    let base = this.addr();
    let flags = e.mem.u32(base + 0x118);
    let source = e.mem.u32(base + 0xc);
    if flags & dirty != 0 && source != 0 {
        let level = byte_at_50(e, Ptr::new(source), index);
        let level = f64::from(level) / e.global::<f64>(DIVISOR);
        e.set_global(cache, crate::native::to_float(level));
        let flags = e.mem.u32(base + 0x118);
        e.mem.set_u32(base + 0x118, flags & !dirty);
    }
    x87_quiet(e.global::<f32>(cache))
}

// Typed from 00595ea0
/// Level 0 of the object at +0xc over 6.0, cached at `011ca9e8` (bit 0x100 of +0x118 refreshes).
pub fn level_0(e: &mut Engine, this: Ptr) -> f32 {
    cached_level(e, this, 0x100, 0, CACHED_LEVEL)
}

// Typed from 00595f10
/// The byte at +0x50 + index for index 0..=3, else 0.
pub fn byte_at_50(e: &mut Engine, this: Ptr, index: i32) -> u8 {
    if (0..4).contains(&index) {
        e.mem.u8(this.addr().wrapping_add(index as u32) + 0x50)
    } else {
        0
    }
}

// Typed from 00595f50
/// Level 1 of the object at +0xc over 6.0, cached at `011ca9ec` (bit 0x200 of +0x118 refreshes).
pub fn level_1(e: &mut Engine, this: Ptr) -> f32 {
    cached_level(e, this, 0x200, 1, CACHED_LEVEL + 4)
}

// Typed from 00595fc0
/// Level 2 of the object at +0xc over 6.0, cached at `011ca9f0` (bit 0x400 of +0x118 refreshes).
pub fn level_2(e: &mut Engine, this: Ptr) -> f32 {
    cached_level(e, this, 0x400, 2, CACHED_LEVEL + 8)
}

// Typed from 00596030
/// Level 3 of the object at +0xc over 6.0, cached at `011ca9f4` (bit 0x800 of +0x118 refreshes).
pub fn level_3(e: &mut Engine, this: Ptr) -> f32 {
    cached_level(e, this, 0x800, 3, CACHED_LEVEL + 0xc)
}

// Typed from 005960a0
/// `MediaLocationController`'s destructor: the two vtables stored, `0046ffb0` on the six lists,
/// `00591300` on +0x54 and +0x18, then the base destructor `00483630`.
pub fn controller_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_40c4);
    e.mem.set_u32(base + 0x18, 0x0103_40ac);
    for offset in [0xb0u32, 0xa8, 0xa0, 0x98, 0x90, 0x88] {
        e.call(0x0046_ffb0, &args![base + offset]);
    }
    e.call(0x0059_1300, &args![base + 0x54]);
    e.call(0x0059_1300, &args![base + 0x18]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

/// The media set's six tracks.
const TRACKS: [u32; 6] = [0x48, 0x58, 0x68, 0x78, 0x88, 0x98];
/// `BSStringT`'s set (`004037f0`: text, length).
const STRING_SET: u32 = 0x0040_37f0;
/// The audio media helpers on channel 2: whether media plays (`00830750`), its length
/// (`00830970`), its position (`00830a20`), the fade out (`00830680`: milliseconds, then the
/// media type), the start (`008300c0`, seven words), the update after it (`008304c0`), the played
/// length (`008308c0`), pause and unpause (`008305e0`, `00830610`).
const MEDIA_IS_PLAYING: u32 = 0x0083_0750;
const MEDIA_LENGTH: u32 = 0x0083_0970;
const MEDIA_POSITION: u32 = 0x0083_0a20;
const MEDIA_FADE_OUT: u32 = 0x0083_0680;
const MEDIA_START: u32 = 0x0083_00c0;
const MEDIA_UPDATE: u32 = 0x0083_04c0;
const MEDIA_PLAYED: u32 = 0x0083_08c0;
const MEDIA_PAUSE: u32 = 0x0083_05e0;
const MEDIA_UNPAUSE: u32 = 0x0083_0610;
/// `_ftol2_sse` (`00ec62c0`): the value in ST0 truncated.
const FTOL: u32 = 0x00ec_62c0;
/// The sound helpers: `BSAudio::QInstance` (`00453a70`), `GetSoundHandleByNumericID`
/// (`00ad73b0`), `BSSoundHandle::Play` (`00ad8830`) and the handle's destructor (`00483710`).
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_HANDLE_BY_ID: u32 = 0x00ad_73b0;
const SOUND_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
/// The object byte `00598060` compares with +0x32 (`0071aa80`).
const LOCATION_BYTE: u32 = 0x0071_aa80;
/// The menu packer's recompute (`007037c0`), run on the last controller.
const MENU_PACKER_RECOMPUTE: u32 = 0x0070_37c0;

// Typed from 005963d0
/// `MediaLocationController`'s record reader (`RET 4`: the `TESFile`): `LoadForm`, `00484ab0(0)`
/// and each chunk: `EDID`, `OBND`, `FULL` (+0x18), `NAM1`..`NAM7` (words at +0x6C, +0x70, +0x74,
/// +0x7C, +0x80, +0x84, +0x78), `FNAM`/`RNAM` (words at +0x64/+0x60) and the six `xNAM` chunks
/// (a form id added to the list at +0x88..+0xB0; `WNAM` is skipped). True.
pub fn controller_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    let id = e.mem.alloc(4);
    let copy = e.mem.alloc(4);
    e.mem.set_u32(id, 0);
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    loop {
        let chunk = e.call(0x0047_26b0, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        let list = match chunk {
            0x4d41_4e48 => Some(0x88u32), // HNAM
            0x4d41_4e5a => Some(0x90),    // ZNAM
            0x4d41_4e58 => Some(0x98),    // XNAM
            0x4d41_4e59 => Some(0xa0),    // YNAM
            0x4d41_4e4c => Some(0xa8),    // LNAM
            0x4d41_4e47 => Some(0xb0),    // GNAM
            _ => None,
        };
        if let Some(list) = list {
            e.call(0x0047_27f0, &args![file, id]);
            e.mem.set_u32(copy, e.mem.u32(id));
            e.call(0x005a_e3d0, &args![base + list, copy]);
        } else {
            match chunk {
                // FULL
                0x4c4c_5546 => {
                    let full = if this.is_null() { 0 } else { base + 0x18 };
                    e.call(0x0048_7050, &args![full, file]);
                }
                // NAM1 .. NAM7
                0x314d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x6c]);
                }
                0x324d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x70]);
                }
                0x334d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x74]);
                }
                0x344d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x7c]);
                }
                0x354d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x80]);
                }
                0x364d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x84]);
                }
                0x374d_414e => {
                    e.call(0x0047_27f0, &args![file, base + 0x78]);
                }
                // EDID
                0x4449_4445 => {
                    let size = e.mem.u32(file.addr() + FILE_CHUNK_SIZE);
                    e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                        e.call(0x0047_2890, &args![file, text, 0x200u32]);
                        e.vcall(base, 0x134, &args![text]);
                    });
                }
                // OBND
                0x444e_424f => {
                    e.vcall(base, 0xe0, &args![file]);
                }
                // RNAM
                0x4d41_4e52 => {
                    e.call(0x0047_27f0, &args![file, id]);
                    e.mem.set_u32(base + 0x60, e.mem.u32(id));
                }
                // FNAM
                0x4d41_4e46 => {
                    e.call(0x0047_27f0, &args![file, id]);
                    e.mem.set_u32(base + 0x64, e.mem.u32(id));
                }
                _ => {}
            }
        }
        if !e.call(0x0047_26f0, &args![file]).bool() {
            break;
        }
    }
    e.mem.free(copy);
    e.mem.free(id);
    true
}

// Typed from 005974f0
/// The media location controller's defaults: three floats from the exe's constants at +0x70,
/// +0x74 and +0x7C, 0x40 at +0x80, 0x150 at +0x84, its six lists emptied, then 0, 1 and 0 at
/// +0x60, +0x64 and +0x68.
pub fn controller_reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (offset, constant) in [
        (0x70u32, 0x0102_6994u32),
        (0x74, 0x0103_40a4),
        (0x7c, 0x0103_4294),
    ] {
        let value = e.global::<f32>(constant);
        e.mem.set_f32(base + offset, x87_quiet(value));
    }
    e.mem.set_u32(base + 0x80, 0x40);
    e.mem.set_u32(base + 0x84, 0x150);
    typed_call!(FAMILY, 0x0059_75b0, controller_clear_lists(e, this));
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x64, 1);
    e.mem.set_u32(base + 0x68, 0);
}

// Typed from 005975b0
/// Empties the media location controller's six lists (+0x88 .. +0xB0).
pub fn controller_clear_lists(e: &mut Engine, this: Ptr) {
    for list in CONTROLLER_LISTS {
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, Ptr::new(this.addr() + list))
        );
    }
}

// Typed from 005977d0
/// A media set track's constructor: the name string (its constructor, then set empty), the float
/// at `01034424` at +8 and the one at `01016410` at +0xC. Answers `this`.
pub fn track_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0040_37b0, &args![this]);
    e.call(STRING_SET, &args![this, 0u32, 0u32]);
    let value = e.global::<f32>(0x0103_4424);
    e.mem.set_f32(base + 8, x87_quiet(value));
    let value = e.global::<f32>(0x0101_6410);
    e.mem.set_f32(base + 0xc, x87_quiet(value));
    this
}

// Typed from 00597850
/// Resets a media set's track: the name set empty, the float at `0103395c` at +8 and the one at
/// `01016410` at +0xC.
pub fn track_reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(STRING_SET, &args![this, 0u32, 0u32]);
    let value = e.global::<f32>(0x0103_395c);
    e.mem.set_f32(base + 8, x87_quiet(value));
    let value = e.global::<f32>(0x0101_6410);
    e.mem.set_f32(base + 0xc, x87_quiet(value));
}

// Typed from 00597610
/// `MediaSet`'s constructor: the base and component constructors by address, the vtables, the six
/// tracks at +0x48..+0x98 constructed and reset, the form type 0x6F, the word at +0x44 -1, the
/// floats at +0xAC..+0xB8 cleared, the global `011ca9fc` cleared and the bytes at +0x28..+0x34.
/// Answers `this`.
pub fn media_set_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.call(0x0040_2d00, &args![base + 0x18]);
    e.mem.set_u32(base, 0x0103_42ec);
    e.mem.set_u32(base + 0x18, 0x0103_42d8);
    e.call(0x0040_2d00, &args![base + 0x38]);
    for track in TRACKS {
        typed_call!(
            FAMILY,
            0x0059_77d0,
            track_construct(e, Ptr::new(base + track))
        );
    }
    e.call(0x004f_15a0, &args![this, 0x6fu32]);
    e.mem.set_u32(base + 0x44, 0xffff_ffff);
    for track in TRACKS {
        typed_call!(FAMILY, 0x0059_7850, track_reset(e, Ptr::new(base + track)));
    }
    for offset in [0xacu32, 0xb0, 0xb4, 0xb8] {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0xbc, 0x0);
    e.mem.set_u32(base + 0xc0, 0x0);
    e.mem.set_u32(0x011c_a9fc, 0x0);
    e.mem.set_u32(base + 0x2c, 0x0);
    e.mem.set_u32(base + 0x28, 0x0);
    for offset in [0x30u32, 0x31, 0x33, 0x34] {
        e.mem.set_u8(base + offset, 0x0);
    }
    this
}

// Typed from 00597880
/// The scalar deleting destructor shape of a media set track holder: the destructor body
/// `005978b0`, then the block freed through `00401030` when bit 0 of `flags` is set. Answers
/// `this`.
pub fn media_set_holder_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0059_78b0, media_set_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005978b0
/// `MediaSet`'s destructor body: the vtables back, the six tracks destroyed from the last
/// (`007d9ec0` on +0x98 .. +0x48), the strings at +0x38 and +0x18 (`00591300`) and the `TESForm`
/// base (`00483630`).
pub fn media_set_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_42ec);
    e.mem.set_u32(base + 0x18, 0x0103_42d8);
    for track in [0x98u32, 0x88, 0x78, 0x68, 0x58, 0x48] {
        e.call(0x007d_9ec0, &args![base + track]);
    }
    e.call(0x0059_1300, &args![base + 0x38]);
    e.call(0x0059_1300, &args![base + 0x18]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

// Typed from 00597990
/// Runs the media set for `time` (`RET 0xC`: time, a flag byte, the location object): with an
/// object, by the set's kind at +0x44: 0 `00598550(flag, time, 4)`, 1 `00597a60`, 2 `00598060`
/// (both with the three words), any other false. Without one: kind 3 answers true while
/// `011ca9fc` is past `time` and otherwise runs `00598890(time)` and answers false; kind 0
/// `00598550(flag, time, 4)`; others false.
pub fn run_media_set(e: &mut Engine, this: Ptr, time: u32, flag: u8, location: u32) -> u8 {
    let kind = e.mem.u32(this.addr() + 0x44);
    if location != 0 {
        match kind {
            0 => typed_call!(FAMILY, 0x0059_8550, run_kind_0(e, this, flag, time, 4u32)),
            1 => u8::from(typed_call!(
                FAMILY,
                0x0059_7a60,
                music_type_run(e, this, time, flag, location)
            )),
            2 => u8::from(typed_call!(
                FAMILY,
                0x0059_8060,
                kind_2_run(e, this, time, flag, location)
            )),
            _ => 0,
        }
    } else if kind == 3 {
        if e.global::<u32>(MEDIA_SET_TIME) > time {
            return 1;
        }
        typed_call!(FAMILY, 0x0059_8890, kind_3_run(e, this, time));
        0
    } else if kind == 0 {
        typed_call!(FAMILY, 0x0059_8550, run_kind_0(e, this, flag, time, 4u32))
    } else {
        0
    }
}

/// `FISTP qword` with the rounding control set to chop: the low word of the truncated value, 0
/// for NaN and values out of range.
fn fistp_chop_low(value: f64) -> u32 {
    u32::try_from(engine_core::x87::fistp_chop64(value) & 0xffff_ffff).unwrap_or(0)
}

/// One of `00597a60`'s threshold tests: with `bit` set in the flags byte at +0xA8, the float at
/// `offset` above `level` and below `limit`, the track `choice` is picked and `limit` lowered to
/// it.
#[allow(clippy::too_many_arguments)] // The translation's arguments, one for one.
fn pick_track(
    e: &mut Engine,
    this: u32,
    bit: u8,
    offset: u32,
    level: f64,
    limit: &mut u32,
    choice: &mut u8,
    pick: u8,
) {
    if e.mem.u8(this + 0xa8) & bit == 0 {
        return;
    }
    let threshold = x87_load32(e.mem.u32(this + offset));
    // FCOMPP; TEST AH,5; JP: on only when level < threshold (unordered is not).
    if level.partial_cmp(&threshold) != Some(std::cmp::Ordering::Less) {
        return;
    }
    let current = x87_load32(*limit);
    // TEST AH,0x41; JNZ: on only when current > threshold (unordered is not).
    if current.partial_cmp(&threshold) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    *choice = pick;
    let lower = if current < threshold {
        *limit
    } else {
        e.mem.u32(this + offset)
    };
    *limit = x87_quiet_bits(lower);
}

// Typed from 00597a60
/// The media set's music type run (`RET 0xC`: time, flag, object): a set flag answers false at
/// once; otherwise the current track's length decides a fade and restart, the object's level
/// picks a track by the threshold tables, and a changed state or restart starts it.
pub fn music_type_run(e: &mut Engine, this: Ptr, time: u32, flag: u8, location: u32) -> bool {
    let base = this.addr();
    let playing = e.call(MEDIA_IS_PLAYING, &args![2u32, 0u32]).u8();
    let mut result = true;
    let mut choice = 0u8;
    if flag != 0 {
        return false;
    }
    let thousand = e.global::<f64>(THOUSAND);
    let fade_millis = |e: &mut Engine| {
        let fade = x87_load32(e.mem.u32(base + 0xb4));
        x87_mul(fade, thousand)
    };
    let length = e.call(MEDIA_LENGTH, &args![2u32]).u32();
    let mut restarted = false;
    let start = e.mem.u32(base + 0x2c);
    if start != 0 && length != 0 {
        let end = f64::from(start.wrapping_add(length));
        let fade = fade_millis(e);
        let left = x87_sub(end, fade);
        if left < f64::from(time) {
            let fade = fade_millis(e);
            let millis = e.call(FTOL, &args![fade]).u32();
            e.call(MEDIA_FADE_OUT, &args![millis, 2u32]);
            e.mem.set_u32(base + 0x2c, time);
            if typed_call!(FAMILY, 0x0059_8000, location_state(e, Ptr::new(location))) != 0 {
                return false;
            }
            restarted = true;
        }
    }
    let level =
        x87_load32(typed_call!(FAMILY, 0x0059_8040, level_float(e, Ptr::new(location))).to_bits());
    let hundred = e.global::<f64>(RATIO_LIMIT);
    let level = x87_load32(x87_store32(x87_mul(level, hundred)));
    let mut limit = x87_quiet_bits(e.global::<u32>(RATIO_START));
    let first_set = typed_call!(FAMILY, 0x0059_8020, location_byte_37(e, Ptr::new(location))) != 0;
    let tests: [(u8, u32); 3] = if first_set {
        [(1, 0x54), (2, 0x64), (4, 0x74)]
    } else {
        [(8, 0x84), (0x10, 0x94), (0x20, 0xa4)]
    };
    for (pick, (bit, offset)) in (1u8..).zip(tests) {
        pick_track(e, base, bit, offset, level, &mut limit, &mut choice, pick);
    }
    let unchanged = playing != 0
        && e.mem.u8(base + 0x31) == flag
        && e.mem.u8(base + 0x33)
            == typed_call!(FAMILY, 0x0059_8020, location_byte_37(e, Ptr::new(location)))
        && e.mem.i8(base + 0x34) == choice as i8;
    let due = !unchanged && e.global::<u32>(NEXT_TRACK_TIME) < time;
    if !due && !restarted {
        return result;
    }
    let tracks: [u32; 3] =
        if typed_call!(FAMILY, 0x0059_8020, location_byte_37(e, Ptr::new(location))) != 0 {
            [0x48, 0x58, 0x68]
        } else {
            [0x78, 0x88, 0x98]
        };
    let track = match choice {
        1 => base + tracks[0],
        2 => base + tracks[1],
        3 => base + tracks[2],
        _ => 0,
    };
    if track == 0 {
        if playing != 0 {
            let fade = fade_millis(e);
            let millis = e.call(FTOL, &args![fade]).u32();
            e.call(MEDIA_FADE_OUT, &args![millis, 2u32]);
        }
        result = false;
    } else {
        let delay = x87_load32(e.mem.u32(base + 0xac));
        let next = x87_add(f64::from(time), x87_mul(delay, thousand));
        e.set_global(NEXT_TRACK_TIME, fistp_chop_low(next));
        let mut offset = 0u32;
        if e.call(MEDIA_POSITION, &args![2u32]).u32() != 0 && !restarted {
            let position = e.call(MEDIA_POSITION, &args![2u32]).u32();
            offset = time.wrapping_sub(position);
        }
        let volume = x87_quiet_bits(e.mem.u32(track + 8));
        let fresh =
            u32::from(typed_call!(FAMILY, 0x0059_8000, location_state(e, Ptr::new(location))) == 0);
        let fade = fistp_chop_low(fade_millis(e));
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, track));
        e.call(
            MEDIA_START,
            &args![2u32, name, fade, fresh, 1u32, volume, offset],
        );
        e.call(MEDIA_UPDATE, &args![]);
        e.mem.set_u32(base + 0x2c, time);
    }
    e.mem.set_u8(base + 0x31, flag);
    let byte = typed_call!(FAMILY, 0x0059_8020, location_byte_37(e, Ptr::new(location)));
    e.mem.set_u8(base + 0x33, byte);
    e.mem.set_u8(base + 0x34, choice);
    result
}

// Typed from 00598000
/// Bits 4 and 5 of the word at +0x6C (`SAR 4`, then `AND 3`).
pub fn location_state(e: &mut Engine, this: Ptr) -> u32 {
    ((e.mem.i32(this.addr() + 0x6c) >> 4) & 3) as u32
}

// Typed from 00598020
/// The byte at +0x37.
pub fn location_byte_37(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x37)
}

// Typed from 00598040
/// A plain getter: the float at +0x3c of `this`, in `ST0`.
pub fn level_float(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr() + 0x3c)
}

/// The word in the item slot of a list node.
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The sound sequence these functions share: the form id of `form` (`0084e3a0`), a sound handle
/// on the stack from `BSAudio::GetSoundHandleByNumericID(handle, id, 0x901)` on
/// `BSAudio::QInstance()`, `BSSoundHandle::Play(0)` on what it returns, then the handle's
/// destructor.
fn play_form_sound(e: &mut Engine, form: u32) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    e.with_stack(0xc, |e, handle| {
        let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
        let sound = e
            .call(AUDIO_HANDLE_BY_ID, &args![audio, handle, id, 0x901u32])
            .u32();
        e.call(SOUND_PLAY, &args![sound, 0u32]);
        e.call(SOUND_HANDLE_DESTROY, &args![handle]);
    });
}

/// The float at `offset` times 1000.0 (`FLD`, `FMUL double [01017b70]`).
fn millis_of(e: &mut Engine, base: u32, offset: u32) -> f64 {
    let thousand = e.global::<f64>(THOUSAND);
    x87_mul(x87_load32(e.mem.u32(base + offset)), thousand)
}

// Typed from 00598060
/// The media set's kind-2 run (`RET 0xC`: time, flag, object). Channel 3 playing, the
/// object's level below 100.0 (`low`). A set flag while +0x31 is clear zeroes `011dd37c`. When
/// the start time and channel 2's played length are set and their sum less the fade is below
/// `time`, channel 2 fades out, +0x2C becomes `time`, and the answer is false when the object's
/// state is set; otherwise it counts as a restart. A change or restart picks the track, starts it
/// on channel 3 and keeps the flag, the object's byte and `low`. Without a change: when not
/// `low`, `time` past `011ca9fc` and +0x30 clear, channel 3 fades out if playing; false. True
/// otherwise.
pub fn kind_2_run(e: &mut Engine, this: Ptr, time: u32, flag: u8, location: u32) -> bool {
    let base = this.addr();
    let playing = e.call(MEDIA_IS_PLAYING, &args![3u32, 1u32]).u8();
    let mut result = true;
    let level = f64::from(typed_call!(
        FAMILY,
        0x0059_8040,
        level_float(e, Ptr::new(location))
    ));
    let hundred = e.global::<f64>(RATIO_LIMIT);
    let low = u8::from(level < hundred);
    if e.mem.u8(base + 0x31) == 0 && flag != 0 {
        e.set_global(NEXT_TRACK_TIME, 0u32);
    }
    let played = e.call(MEDIA_PLAYED, &args![2u32]).u32();
    let mut restarted = false;
    let start = e.mem.u32(base + 0x2c);
    if start != 0 && played != 0 {
        let end = f64::from(start.wrapping_add(played));
        let left = x87_sub(end, millis_of(e, base, 0xb4));
        if left < f64::from(time) {
            let fade = millis_of(e, base, 0xb4);
            let millis = e.call(FTOL, &args![fade]).u32();
            e.call(MEDIA_FADE_OUT, &args![millis, 2u32]);
            e.mem.set_u32(base + 0x2c, time);
            if typed_call!(FAMILY, 0x0059_8000, location_state(e, Ptr::new(location))) != 0 {
                return false;
            }
            restarted = true;
        }
    }
    let changed = playing == 0
        || e.mem.u8(base + 0x31) != flag
        || e.mem.u8(base + 0x32) != e.call(LOCATION_BYTE, &args![location]).u8()
        || (e.mem.u8(base + 0x34) != low && e.mem.u8(base + 0x34) == 0);
    if (changed && e.global::<u32>(NEXT_TRACK_TIME) < time) || restarted {
        let track;
        if flag != 0 {
            if e.mem.u32(base + 0xbc) != 0 && e.mem.u8(base + 0x30) == 0 {
                let form = e.mem.u32(base + 0xbc);
                play_form_sound(e, form);
            }
            track = base + 0x48;
            e.mem.set_u8(base + 0x30, 1);
        } else if e.call(LOCATION_BYTE, &args![location]).u8() != 0 {
            if e.mem.u8(base + 0x30) != 0 && e.mem.u32(base + 0xc0) != 0 {
                let form = e.mem.u32(base + 0xc0);
                play_form_sound(e, form);
            }
            track = base + 0x68;
            e.mem.set_u8(base + 0x30, 0);
        } else {
            if e.mem.u8(base + 0x30) != 0 && e.mem.u32(base + 0xc0) != 0 {
                let form = e.mem.u32(base + 0xc0);
                play_form_sound(e, form);
            }
            track = base + 0x58;
            e.mem.set_u8(base + 0x30, 0);
        }
        if track == 0 {
            let fade = millis_of(e, base, 0xb4);
            let millis = e.call(FTOL, &args![fade]).u32();
            e.call(MEDIA_FADE_OUT, &args![millis, 3u32]);
            result = false;
        } else {
            e.set_global(NEXT_TRACK_TIME, time);
            if flag == 0 {
                let delay = millis_of(e, base, 0xac);
                let next = x87_add(delay, f64::from(e.global::<u32>(NEXT_TRACK_TIME)));
                e.set_global(NEXT_TRACK_TIME, fistp_chop_low(next));
            }
            let mut offset = 0u32;
            if e.call(MEDIA_POSITION, &args![3u32]).u32() != 0 && !restarted {
                let position = e.call(MEDIA_POSITION, &args![3u32]).u32();
                offset = time.wrapping_sub(position);
            }
            let volume = x87_quiet_bits(e.mem.u32(track + 8));
            let fade = if track == base + 0x48 {
                1000
            } else {
                fistp_chop_low(millis_of(e, base, 0xb4))
            };
            let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, track));
            e.call(
                MEDIA_START,
                &args![3u32, name, fade, 1u32, 1u32, volume, offset],
            );
            e.call(MEDIA_UPDATE, &args![]);
        }
        e.mem.set_u8(base + 0x31, flag);
        let byte = e.call(LOCATION_BYTE, &args![location]).u8();
        e.mem.set_u8(base + 0x32, byte);
        e.mem.set_u8(base + 0x34, low);
    } else if low == 0 && time > e.global::<u32>(MEDIA_SET_TIME) && e.mem.u8(base + 0x30) == 0 {
        if playing != 0 {
            let fade = millis_of(e, base, 0xb4);
            let millis = e.call(FTOL, &args![fade]).u32();
            e.call(MEDIA_FADE_OUT, &args![millis, 3u32]);
        }
        result = false;
    }
    result
}

/// Starts the track at +0x48 on `channel`: its fade (+0xB0 seconds, truncated), volume (+0x50)
/// and no offset.
fn start_first_track(e: &mut Engine, base: u32, channel: u32) {
    let volume = x87_quiet_bits(e.mem.u32(base + 0x50));
    let fade = fistp_chop_low(millis_of(e, base, 0xb0));
    let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x48));
    e.call(
        MEDIA_START,
        &args![channel, name, fade, 1u32, 1u32, volume, 0u32],
    );
}

// Typed from 00598550
/// The media set's kind-0 run (`RET 0xC`: flag, time, channel). With the flag: when the channel
/// is not playing and +0x30 is clear, the sound at +0xBC plays (when set), `011ca9fc` becomes
/// `time - 1`, +0x30 is set and the track at +0x48 starts, then the media update and pause. Then
/// unpause and +0x30 set when `011ca9fc` plus +0xAC is below `time`; and when the channel's
/// played length is set and `time` passed `011ca9fc` plus it less 1000, the track starts again,
/// the update runs and `011ca9fc` becomes `time`. Without the flag: when the channel plays and
/// +0x30 is set it fades out (+0xB0 seconds), the sound at +0xC0 plays (when set), `011ca9fc`
/// becomes `time` plus +0xB4 seconds (truncated), the menu packer recomputes on `011dd374` with
/// it when that is set, and +0x30 is cleared. Answers the flag.
pub fn run_kind_0(e: &mut Engine, this: Ptr, flag: u8, time: u32, channel: u32) -> u8 {
    let base = this.addr();
    if flag != 0 {
        let playing = e.call(MEDIA_IS_PLAYING, &args![channel, 0u32]).u8();
        if playing == 0 && e.mem.u8(base + 0x30) == 0 {
            if e.mem.u32(base + 0xbc) != 0 && e.mem.u8(base + 0x30) == 0 {
                let form = e.mem.u32(base + 0xbc);
                play_form_sound(e, form);
            }
            e.set_global(MEDIA_SET_TIME, time.wrapping_sub(1));
            e.mem.set_u8(base + 0x30, 1);
            start_first_track(e, base, channel);
            e.call(MEDIA_UPDATE, &args![]);
            e.call(MEDIA_PAUSE, &args![]);
        }
        let set_time = f64::from(e.global::<u32>(MEDIA_SET_TIME));
        let until = x87_add(set_time, x87_m32(e.mem.u32(base + 0xac)));
        if until < f64::from(time) {
            e.call(MEDIA_UNPAUSE, &args![]);
            e.mem.set_u8(base + 0x30, 1);
        }
        let played = e.call(MEDIA_PLAYED, &args![channel]).u32();
        if played != 0 {
            let end = e
                .global::<u32>(MEDIA_SET_TIME)
                .wrapping_add(played)
                .wrapping_sub(1000);
            if time > end {
                start_first_track(e, base, channel);
                e.call(MEDIA_UPDATE, &args![]);
                e.set_global(MEDIA_SET_TIME, time);
            }
        }
    } else {
        let mut faded = false;
        if e.call(MEDIA_IS_PLAYING, &args![channel, 0u32]).bool() && e.mem.u8(base + 0x30) != 0 {
            faded = true;
            let fade = millis_of(e, base, 0xb0);
            let millis = e.call(FTOL, &args![fade]).u32();
            e.call(MEDIA_FADE_OUT, &args![millis, channel]);
        }
        if faded {
            if e.mem.u32(base + 0xc0) != 0 {
                let form = e.mem.u32(base + 0xc0);
                play_form_sound(e, form);
            }
            let next = x87_add(f64::from(time), millis_of(e, base, 0xb4));
            e.set_global(MEDIA_SET_TIME, fistp_chop_low(next));
            let packer = e.global::<u32>(LAST_CONTROLLER);
            if packer != 0 {
                let set_time = e.global::<u32>(MEDIA_SET_TIME);
                e.call(MENU_PACKER_RECOMPUTE, &args![packer, set_time]);
            }
            e.mem.set_u8(base + 0x30, 0);
        }
    }
    flag
}

// Typed from 00598890
/// The media set's kind-3 run (`RET 4`: time). True at once unless `time` passed `011ca9fc`.
/// Otherwise the object `008d8520` gives on `011dea10` decides which sound plays and how long
/// the media set time advances by.
pub fn kind_3_run(e: &mut Engine, this: Ptr, time: u32) -> bool {
    let base = this.addr();
    if time <= e.global::<u32>(MEDIA_SET_TIME) {
        return true;
    }
    let holder = e.global::<u32>(OWNER_POINTER);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, holder));
    let first = if object != 0 {
        let low = f64::from(typed_call!(
            FAMILY,
            0x0059_5ea0,
            level_0(e, Ptr::new(object))
        ));
        let middle = e.call(0x0096_6a20, &args![object]).f64();
        if matches!(
            middle.partial_cmp(&low),
            None | Some(std::cmp::Ordering::Less)
        ) {
            false
        } else {
            let middle = e.call(0x0096_6a20, &args![object]).f64();
            let high = f64::from(typed_call!(
                FAMILY,
                0x0059_6030,
                level_3(e, Ptr::new(object))
            ));
            high >= middle
        }
    } else {
        true
    };
    let (sound, a, b) = if first {
        (0xbcu32, 0xb4u32, 0xacu32)
    } else {
        (0xc0, 0xb8, 0xb0)
    };
    let form = e.mem.u32(base + sound);
    play_form_sound(e, form);
    let pushed_first = millis_of(e, base, a);
    let pushed_first = e.call(FTOL, &args![pushed_first]).u32();
    let pushed_second = millis_of(e, base, b);
    let pushed_second = e.call(FTOL, &args![pushed_second]).u32();
    let span = e
        .call(0x0094_4460, &args![pushed_second, pushed_first])
        .u32();
    e.set_global(MEDIA_SET_TIME, span.wrapping_add(time));
    true
}

/// `__RTDynamicCast` (cdecl), the `TESForm` source type descriptor, and the media set's and ammo
/// effect's targets.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE: u32 = 0x0118_3028;
const MEDIA_SET_TYPE: u32 = 0x0118_6168;
const AMMO_EFFECT_TYPE: u32 = 0x0118_6474;
/// A track's string: set (`004037f0`), copy (`004047f0`), compare (`00408a80`) and destructor
/// (`007d9ec0`).
const STRING_COPY: u32 = 0x0040_47f0;
const STRING_COMPARE: u32 = 0x0040_8a80;
const STRING_DESTROY: u32 = 0x007d_9ec0;

/// Puts a track passed by value (its four words) into a stack block for `f`, as the exe has it in
/// its argument area.
fn track_on_stack<R>(
    e: &mut Engine,
    text: u32,
    lengths: u32,
    volume: f32,
    other: f32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(0x10, |e, track| {
        let t = track.addr();
        e.mem.set_u32(t, text);
        e.mem.set_u32(t + 4, lengths);
        e.mem.set_u32(t + 8, volume.to_bits());
        e.mem.set_u32(t + 0xc, other.to_bits());
        f(e, t)
    })
}

/// A media set track copied into a stack temporary (`00599780`) from `source`, handed to `f` as
/// its four words.
fn copied_track<R>(e: &mut Engine, source: u32, f: impl FnOnce(&mut Engine, [u32; 4]) -> R) -> R {
    e.with_stack(0x10, |e, temp| {
        typed_call!(FAMILY, 0x0059_9780, track_copy(e, temp, source));
        let t = temp.addr();
        let words = [
            e.mem.u32(t),
            e.mem.u32(t + 4),
            e.mem.u32(t + 8),
            e.mem.u32(t + 0xc),
        ];
        f(e, words)
    })
}

// Typed from 00599550
/// `MediaSet`'s copy (`RET 4`: the source form): nothing when the cast fails; otherwise the word
/// at +0x44, each of the six tracks (a copy of the source's, assigned by value through
/// `00599700`), the byte at +0xA8, the floats +0xAC..+0xB8, the sound words +0xBC and +0xC0, then
/// `TESForm::CopyAllComponents`.
pub fn media_set_copy(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, MEDIA_SET_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    let word = e.mem.u32(other + 0x44);
    e.mem.set_u32(base + 0x44, word);
    for track in TRACKS {
        copied_track(e, other + track, |e, w| {
            typed_call!(
                FAMILY,
                0x0059_9700,
                track_assign(
                    e,
                    Ptr::new(base + track),
                    w[0],
                    w[1],
                    f32::from_bits(w[2]),
                    f32::from_bits(w[3])
                )
            );
        });
    }
    let byte = e.mem.u8(other + 0xa8);
    e.mem.set_u8(base + 0xa8, byte);
    for offset in [0xacu32, 0xb0, 0xb4, 0xb8] {
        let value = x87_quiet_bits(e.mem.u32(other + offset));
        e.mem.set_u32(base + offset, value);
    }
    for offset in [0xbcu32, 0xc0] {
        let word = e.mem.u32(other + offset);
        e.mem.set_u32(base + offset, word);
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, other)
    );
}

// Typed from 00599700
/// A media set track's assignment from a track passed by value (`RET 0x10`): the string set to
/// the argument's text (length 0), the two floats copied (FLD/FSTP), then the argument's string
/// destroyed.
pub fn track_assign(e: &mut Engine, this: Ptr, text: u32, lengths: u32, volume: f32, other: f32) {
    let base = this.addr();
    track_on_stack(e, text, lengths, volume, other, |e, track| {
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, track));
        e.call(STRING_SET, &args![this, name, 0u32]);
        let value = x87_quiet_bits(e.mem.u32(track + 8));
        e.mem.set_u32(base + 8, value);
        let value = x87_quiet_bits(e.mem.u32(track + 0xc));
        e.mem.set_u32(base + 0xc, value);
        e.call(STRING_DESTROY, &args![track]);
    });
}

// Typed from 00599780
/// A media set track's copy constructor (`RET 4`: the source track): the string (`004047f0`),
/// then the floats at +8 and +0xC (FLD/FSTP). Answers `this`.
pub fn track_copy(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let base = this.addr();
    e.call(STRING_COPY, &args![this, source]);
    let value = x87_quiet_bits(e.mem.u32(source + 8));
    e.mem.set_u32(base + 8, value);
    let value = x87_quiet_bits(e.mem.u32(source + 0xc));
    e.mem.set_u32(base + 0xc, value);
    this
}

// Typed from 005997c0
/// `MediaSet`'s compare (`RET 4`: the other form; true when they differ): true without the cast,
/// when the words at +0x44 differ, when `00599a50` answers true for one of the six tracks (given
/// a copy of the other's), when the bytes at +0xA8, the floats +0xAC..+0xB8 or the words +0xBC,
/// +0xC0 differ, or when `TESForm::CompareAllComponents` answers true.
pub fn media_set_differs(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, MEDIA_SET_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if e.mem.u32(other + 0x44) != e.mem.u32(base + 0x44) {
        return true;
    }
    for track in TRACKS {
        let differs = copied_track(e, other + track, |e, w| {
            typed_call!(
                FAMILY,
                0x0059_9a50,
                track_differs(
                    e,
                    Ptr::new(base + track),
                    w[0],
                    w[1],
                    f32::from_bits(w[2]),
                    f32::from_bits(w[3])
                )
            )
        });
        if differs {
            return true;
        }
    }
    if e.mem.i8(base + 0xa8) != e.mem.i8(other + 0xa8) {
        return true;
    }
    for offset in [0xacu32, 0xb0, 0xb4, 0xb8] {
        let mine = x87_load32(e.mem.u32(base + offset));
        let theirs = x87_load32(e.mem.u32(other + offset));
        if theirs != mine {
            return true;
        }
    }
    for offset in [0xbcu32, 0xc0] {
        if e.mem.u32(base + offset) != e.mem.u32(other + offset) {
            return true;
        }
    }
    typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, other)
    ) != 0
}

// Typed from 00599a50
/// A media set track's compare with a track passed by value (`RET 0x10`): true when a float (+8,
/// +0xC) differs from the argument's (unordered counts as different); otherwise true when the
/// strings' compare answers 0. The argument's string is destroyed before each answer.
pub fn track_differs(
    e: &mut Engine,
    this: Ptr,
    text: u32,
    lengths: u32,
    volume: f32,
    other: f32,
) -> bool {
    let base = this.addr();
    track_on_stack(e, text, lengths, volume, other, |e, track| {
        for offset in [8u32, 0xc] {
            let mine = x87_load32(e.mem.u32(base + offset));
            let theirs = x87_load32(e.mem.u32(track + offset));
            if theirs != mine {
                e.call(STRING_DESTROY, &args![track]);
                return true;
            }
        }
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, track));
        let order = e.call(STRING_COMPARE, &args![this, name, 0u32]).u32();
        e.call(STRING_DESTROY, &args![track]);
        order == 0
    })
}

/// `TESAmmoEffect`'s vtables (stored by its constructor and destructor).
const AMMO_VTABLE: u32 = 0x0103_449c;
const AMMO_COMPONENT_VTABLE: u32 = 0x0103_4484;

// Typed from 00599c40
/// `TESAmmoEffect`'s constructor: the base and component constructors, the vtables, the 0xC bytes
/// at +0x24 cleared and the form type 0x72. Answers `this`.
pub fn ammo_effect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.call(0x0040_2d00, &args![base + 0x18]);
    e.mem.set_u32(base, AMMO_VTABLE);
    e.mem.set_u32(base + 0x18, AMMO_COMPONENT_VTABLE);
    e.call(0x0040_3d30, &args![base + 0x24, 0x0u32, 0xcu32]);
    e.call(0x004f_15a0, &args![this, 0x72u32]);
    this
}

// Typed from 00599cd0
/// `TESAmmoEffect`'s scalar deleting destructor: the destructor `00599d00`, then the block freed
/// on bit 0 of `flags`. Answers `this`.
pub fn ammo_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0059_9d00, ammo_effect_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00599b30
/// Resets a `MediaSet`: its six tracks (`00597850`), the four floats at +0xAC..+0xB8 to 0.0 and
/// the two sound words at +0xBC and +0xC0 to 0.
pub fn media_set_reset_all(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for track in TRACKS {
        typed_call!(FAMILY, 0x0059_7850, track_reset(e, Ptr::new(base + track)));
    }
    for offset in [0xacu32, 0xb0, 0xb4, 0xb8] {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0xbc, 0);
    e.mem.set_u32(base + 0xc0, 0);
}

// Typed from 00599bd0
/// Resets a `MediaSet`'s six tracks (`00597850`) and its two sound words at +0xBC and +0xC0.
pub fn media_set_reset_tracks(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for track in TRACKS {
        typed_call!(FAMILY, 0x0059_7850, track_reset(e, Ptr::new(base + track)));
    }
    e.mem.set_u32(base + 0xbc, 0);
    e.mem.set_u32(base + 0xc0, 0);
}

// Typed from 00599d00
/// `TESAmmoEffect`'s destructor: the vtables back, the name at +0x18 destroyed (`00591300`) and
/// the `TESForm` base (`00483630`).
pub fn ammo_effect_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, AMMO_VTABLE);
    e.mem.set_u32(base + 0x18, AMMO_COMPONENT_VTABLE);
    e.call(0x0059_1300, &args![base + 0x18]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

// Typed from 00599d70
/// `TESAmmoEffect`'s record reader (`RET 4`: the `TESFile`): false unless the form type byte is
/// 0x72; otherwise `LoadForm`, `00484ab0(0)` and each chunk: `EDID`, `OBND`, `FULL` and `DATA`
/// (0xC bytes at +0x24, swapped by `005a6b10` when the file asks for swapped words). True.
pub fn ammo_effect_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let form_type = e.call(0x0047_2660, &args![file]).u8();
    if form_type != 0x72 {
        return false;
    }
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    loop {
        let chunk = e.call(0x0047_26b0, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            // OBND
            0x444e_424f => {
                e.vcall(base, 0xe0, &args![file]);
            }
            // DATA
            0x4154_4144 => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, base, file.addr(), base + 0x24, 0xc)
                );
                if e.mem.u8(file.addr() + FILE_SWAPPED) != 0 {
                    e.call(0x005a_6b10, &args![base + 0x24]);
                }
            }
            // EDID
            0x4449_4445 => {
                let size = e.mem.u32(file.addr() + FILE_CHUNK_SIZE);
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    e.call(0x0047_2890, &args![file, text, 0x200u32]);
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            // FULL
            0x4c4c_5546 => {
                let full = if this.is_null() { 0 } else { base + 0x18 };
                e.call(0x0048_7050, &args![full, file]);
            }
            _ => {}
        }
        if !e.call(0x0047_26f0, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 00599ef0
/// `TESAmmoEffect`'s record writer: `StartForm`, `TESFullName::Save` on +0x18, the 0xC bytes at
/// +0x24 as `__SaveData`, each side swapped by `005a6b10` when `00401500` answers true, then
/// `CloseForm`.
pub fn ammo_effect_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    e.call(0x0048_7010, &args![base + 0x18]);
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(0x005a_6b10, &args![base + 0x24]);
    }
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, base, base + 0x24, 0xcu32)
    );
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(0x005a_6b10, &args![base + 0x24]);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 00599f60
/// `TESAmmoEffect`'s copy (`RET 4`: the source form): nothing without the cast; otherwise the
/// 0xC bytes at +0x24 copied and `TESForm::CopyAllComponents` given the uncast source.
pub fn ammo_effect_copy(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, AMMO_EFFECT_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    e.call(0x0040_1460, &args![base + 0x24, other + 0x24, 0xcu32]);
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, source)
    );
}

// Typed from 00599fc0
/// `TESAmmoEffect`'s compare (`RET 4`: the other form; true when they differ): true when the
/// cast fails or `_memcmp` of the 0xC bytes at +0x24 is not 0, otherwise
/// `TESForm::CompareAllComponents`.
pub fn ammo_effect_compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, AMMO_EFFECT_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if e.call(0x00ec_4835, &args![base + 0x24, other + 0x24, 0xcu32])
        .u32()
        != 0
    {
        return true;
    }
    typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, other)
    ) != 0
}

// Typed from 0059a030
/// Applies the ammo effects of the list `effects` of type `kind` to `value` (cdecl): the effects
/// are first copied into a new list (8 bytes; those whose operation is 1 through `005ae3d0`, the
/// others through `00905820`), then each effect whose type (`0059bb30`) is `kind` adds (operation
/// 0), multiplies by (1) or subtracts (2) its amount (`00759450`) in x87 arithmetic stored as a
/// `float`; the copy is deleted (`004702f0(1)`). No list: `value` itself. The exe leaks a
/// non-empty copy; the port frees it either way.
pub fn ammo_effects_apply(e: &mut Engine, kind: u32, effects: u32, value: f32) -> f32 {
    let mut result = x87_quiet_bits(value.to_bits());
    if effects == 0 {
        return f32::from_bits(result);
    }
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8u32)).addr();
    let copy = if block == 0 {
        0
    } else {
        e.call(0x0096_a2d0, &args![block]).u32()
    };
    let mut node = effects;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        let operation = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, effect));
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if operation == 1 {
            e.call(0x005a_e3d0, &args![copy, slot]);
        } else {
            e.call(0x0090_5820, &args![copy, slot]);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let mut node = copy;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let effect_kind = e.call(0x0059_bb30, &args![effect]).u32();
        let operation = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, effect));
        let amount = x87_store32(e.call(0x0075_9450, &args![effect]).f64());
        if effect_kind != kind {
            continue;
        }
        let current = x87_load32(result);
        let operand = x87_m32(amount);
        match operation {
            0 => result = x87_store32(x87_add(current, operand)),
            1 => result = x87_store32(x87_mul(current, operand)),
            2 => result = x87_store32(x87_sub(current, operand)),
            _ => {}
        }
    }
    if copy != 0 {
        e.call(0x0047_02f0, &args![copy, 1u32]);
    }
    f32::from_bits(x87_quiet_bits(result))
}

/// The six form lists with the chunk each is saved as by `00596790`.
const SAVED_LISTS: [(u32, u32); 6] = [
    (0x88, 0x4d41_4e48), // HNAM
    (0x90, 0x4d41_4e5a), // ZNAM
    (0x98, 0x4d41_4e58), // XNAM
    (0xa0, 0x4d41_4e59), // YNAM
    (0xa8, 0x4d41_4e4c), // LNAM
    (0xb0, 0x4d41_4e47), // GNAM
];
/// The chunk writer (`00485910`, cdecl: the chunk type, the word).
const WRITE_CHUNK: u32 = 0x0048_5910;
/// The file's actual chunk size (+0x25C) and its byte-swapped byte (+0x299), and the runtime's
/// byte-order flag (`011c54ba`): the one-line bodies `00401660`, `00401680` and `00401500`, done
/// here in place.
const FILE_CHUNK_SIZE: u32 = 0x25c;
const FILE_SWAPPED: u32 = 0x299;
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The list count (`005ae380`).
const LIST_COUNT: u32 = 0x005a_e380;

// Typed from 00596790
/// `MediaLocationController`'s record writer: `StartForm`, `TESFullName::Save` on +0x18, then
/// the chunks through `00485910`: `NAM1`..`NAM7` (+0x6C word, +0x70, +0x74, +0x7C floats,
/// +0x80, +0x84 words, +0x78 float), each non-empty form list's form ids (+0x88 `HNAM`, +0x90
/// `ZNAM`, +0x98 `XNAM`, +0xA0 `YNAM`, +0xA8 `LNAM`, +0xB0 `GNAM`), `RNAM` (the form id of +0x60
/// when set), `FNAM` (+0x64), then `CloseForm`.
pub fn controller_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    e.call(0x0048_7010, &args![base + 0x18]);
    let word = e.mem.u32(base + 0x6c);
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, 0x314d_414e, word)
    );
    for (chunk, offset) in [
        (0x324d_414eu32, 0x70u32),
        (0x334d_414e, 0x74),
        (0x344d_414e, 0x7c),
    ] {
        let value = x87_quiet_bits(e.mem.u32(base + offset));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, chunk, value)
        );
    }
    let word = e.mem.u32(base + 0x80);
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, 0x354d_414e, word)
    );
    let word = e.mem.u32(base + 0x84);
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, 0x364d_414e, word)
    );
    let value = x87_quiet_bits(e.mem.u32(base + 0x78));
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, 0x374d_414e, value)
    );
    for (offset, chunk) in SAVED_LISTS {
        let mut node = base + offset;
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            continue;
        }
        while node != 0 {
            let form = list_item(e, node);
            if form == 0 {
                break;
            }
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            e.call(WRITE_CHUNK, &args![chunk, id]);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    let form = e.mem.u32(base + 0x60);
    if form != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.call(WRITE_CHUNK, &args![0x4d41_4e52u32, id]);
    }
    let word = e.mem.u32(base + 0x64);
    e.call(WRITE_CHUNK, &args![0x4d41_4e46u32, word]);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 00596ac0
/// `MediaLocationController`'s copy (`RET 4`: the source form): the source through
/// `__RTDynamicCast(source, 0, 01183028, 0118418c, 0)`; nothing without it. Otherwise
/// `TESForm::CopyAllComponents`, the words +0x6C, +0x80, +0x84, +0x60, +0x64, +0x68 and the
/// floats +0x70, +0x74, +0x7C, +0x78, and each of the six form lists emptied and refilled with
/// the source list's items up to its first empty slot.
pub fn controller_copy(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, 0x0118_418c, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, other)
    );
    let word = e.mem.u32(other + 0x6c);
    e.mem.set_u32(base + 0x6c, word);
    for offset in [0x70u32, 0x74, 0x7c, 0x78] {
        let value = x87_quiet_bits(e.mem.u32(other + offset));
        e.mem.set_u32(base + offset, value);
    }
    for offset in [0x80u32, 0x84, 0x60, 0x64, 0x68] {
        let word = e.mem.u32(other + offset);
        e.mem.set_u32(base + offset, word);
    }
    for offset in CONTROLLER_LISTS {
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, Ptr::new(base + offset))
        );
        let mut node = other + offset;
        while node != 0 && list_item(e, node) != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.call(0x005a_e3d0, &args![base + offset, slot]);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

// Typed from 00596d70
/// `MediaLocationController`'s compare (`RET 4`: the other form; true when they differ): true
/// without the cast, when a word (+0x6C, +0x60, +0x64, +0x68), a float (+0x70, +0x74, +0x7C,
/// +0x78; unordered counts as different) or a word (+0x80, +0x84) differs, or
/// `TESForm::CompareAllComponents` answers true. Then each of the six form lists: true when
/// either first slot is empty, the counts differ, or one of this list's items finds no item of
/// the other list for which its vtable slot 0x10C answers false. False after all six.
pub fn controller_differs(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, 0x0118_418c, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    for offset in [0x6cu32, 0x60, 0x64, 0x68] {
        if e.mem.u32(base + offset) != e.mem.u32(other + offset) {
            return true;
        }
    }
    for offset in [0x70u32, 0x74, 0x7c, 0x78] {
        let mine = x87_load32(e.mem.u32(base + offset));
        let theirs = x87_load32(e.mem.u32(other + offset));
        if theirs != mine {
            return true;
        }
    }
    for offset in [0x80u32, 0x84] {
        if e.mem.u32(base + offset) != e.mem.u32(other + offset) {
            return true;
        }
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, other)
    ) != 0
    {
        return true;
    }
    for offset in CONTROLLER_LISTS {
        if list_item(e, other + offset) == 0 || list_item(e, base + offset) == 0 {
            return true;
        }
        let theirs = e.call(LIST_COUNT, &args![other + offset]).u32();
        let mine = e.call(LIST_COUNT, &args![base + offset]).u32();
        if theirs != mine {
            return true;
        }
        let mut node = base + offset;
        while node != 0 && list_item(e, node) != 0 {
            let mut found = false;
            let mut other_node = other + offset;
            while other_node != 0 && list_item(e, other_node) != 0 {
                let item = list_item(e, node);
                let other_item = list_item(e, other_node);
                if !e.vcall(item, 0x10c, &args![other_item]).bool() {
                    found = true;
                    break;
                }
                other_node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other_node));
            }
            if !found {
                return true;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    false
}
