//! The animation key table registrations (the `NiAnimation` unit at `00a298f0`): the one-shot
//! static initialisers that fill the key type tables (`011f3780` fill, `011f3810` insert,
//! `011f38a0` delete, `011f3930` array, `011f39c0` copy, `011f3a50` save, `011f3ae0` equal, the
//! derivatives, interpolation and curve tables, and the create tables) with this unit's functions,
//! and the two helpers that store one (row, column) pair into every table.
//!
//! Each initialiser runs once, guarded by a byte in the exe's data; later calls answer 0. The
//! writes are plain data stores, no float maths.

use super::FAMILY;
use engine_core::{typed_call, Engine};

/// A guarded registration: answers 0 when the guard byte is set; otherwise runs `body` and sets
/// the guard. The exe's guard is set at different points of each initialiser, so each body sets it
/// itself.
fn guarded(e: &mut Engine, guard: u32) -> bool {
    e.mem.u8(guard) == 0
}

// Typed from 00a299f0
/// A one-shot registration of the colour key tables (no Xbox PDB name; called by the static
/// initialisers of every unit that includes its header): the first call (the guard byte
/// `011f367f` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_colour_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_367f) {
        return 0;
    }
    for at in [
        0x011f_3d68u32,
        0x011f_3c48,
        0x011f_3bb8,
        0x011f_37c8,
        0x011f_3858,
    ] {
        e.mem.set_u32(at, 0);
    }
    e.mem.set_u8(0x011f_367f, 1);
    for (at, value) in [
        (0x011f_3df8u32, 0xe7cd40u32),
        (0x011f_3a98, 0xa29680),
        (0x011f_3a08, 0xa29680),
        (0x011f_3978, 0xe7cd40),
        (0x011f_38e8, 0xa29680),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_376a, 0x14);
    e.mem.set_u32(0x011f_3cd8, 0xa29690);
    e.mem.set_u32(0x011f_3b28, 0xa299c0);
    1
}

// Typed from 00a2a110
/// A one-shot registration of the Euler rotation key tables (no Xbox PDB name): the first call
/// (the guard byte `011f3690` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_euler_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_3690) {
        return 0;
    }
    for at in [0x011f_3d60u32, 0x011f_3c40, 0x011f_3bb0] {
        e.mem.set_u32(at, 0);
    }
    e.mem.set_u8(0x011f_3690, 1);
    for (at, value) in [
        (0x011f_3df0u32, 0xa2a070u32),
        (0x011f_3a90, 0xa2a0e0),
        (0x011f_3a00, 0xa29cf0),
        (0x011f_3970, 0xa29db0),
        (0x011f_38e0, 0xa2a600),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_3768, 0x48);
    for (at, value) in [
        (0x011f_3cd0u32, 0xa29b10u32),
        (0x011f_3b20, 0xa29c20),
        (0x011f_37c0, 0xa29e00),
        (0x011f_3850, 0xa29e40),
    ] {
        e.mem.set_u32(at, value);
    }
    1
}

// Typed from 00a2a4d0
/// A one-shot registration of the 20-byte rotation key tables (no Xbox PDB name): the first call
/// (the guard byte `011f3691` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_20_byte_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_3691) {
        return 0;
    }
    for at in [0x011f_3d6c, 0x011f_3c4c, 0x011f_3bbc, 0x011f_37cc] {
        e.mem.set_u32(at, 0);
    }
    e.mem.set_u8(0x011f_3691, 1);
    for (at, value) in [
        (0x011f_3dfc, 0xa2a320u32),
        (0x011f_3a9c, 0xa2cfd0),
        (0x011f_3a0c, 0xa2ab10),
        (0x011f_397c, 0xa2a1b0),
        (0x011f_38ec, 0xa2a600),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_376b, 0x14);
    e.mem.set_u32(0x011f_3cdc, 0xa2a200);
    e.mem.set_u32(0x011f_3b2c, 0xa2a1a0);
    e.mem.set_u32(0x011f_385c, 0xa2a390);
    1
}

// Typed from 00a2a720
/// A one-shot registration of the float key tables (no Xbox PDB name): the first call (the guard
/// byte `011f3692` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_float_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_3692) {
        return 0;
    }
    for at in [0x011f_3d24, 0x011f_3c04, 0x011f_3b74] {
        e.mem.set_u32(at, 0);
    }
    e.mem.set_u8(0x011f_3692, 1);
    for (at, value) in [
        (0x011f_3db4, 0xa2a5a0u32),
        (0x011f_3a54, 0xa2d230),
        (0x011f_39c4, 0xa2d1e0),
        (0x011f_3934, 0xa2cc90),
        (0x011f_38a4, 0xa2a600),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_3759, 0x8);
    for (at, value) in [
        (0x011f_3c94u32, 0xa2a560u32),
        (0x011f_3ae4, 0xa2d1d0),
        (0x011f_3784, 0xa29680),
        (0x011f_3814, 0xa2a620),
    ] {
        e.mem.set_u32(at, value);
    }
    1
}

// Typed from 00a2aab0
/// A one-shot registration of the position key tables (no Xbox PDB name): the first call (the
/// guard byte `011f3693` clear) stores the table entries, fills row (1, 1) of every table through
/// `00a2aa50` and answers 1; later calls answer 0.
pub fn register_position_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_3693) {
        return 0;
    }
    e.mem.set_u8(0x011f_3693, 1);
    for (at, value) in [
        (0x011f_3dcc, 0xa2a8e0u32),
        (0x011f_3a6c, 0xa2d470),
        (0x011f_39dc, 0xa2a7b0),
        (0x011f_394c, 0xa27040),
        (0x011f_38bc, 0xa2a600),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_375f, 0x10);
    typed_call!(FAMILY, 0x00a2_aa50, store_position_key_row(e, 1, 1));
    1
}

// Typed from 00a2ad80
/// A one-shot registration of the rotation key tables (no Xbox PDB name): the first call (the
/// guard byte `011f3694` clear) stores the table entries and answers 1; later calls answer 0.
pub fn register_rotation_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_3694) {
        return 0;
    }
    for at in [0x011f_3d54, 0x011f_3c34, 0x011f_3ba4] {
        e.mem.set_u32(at, 0);
    }
    e.mem.set_u8(0x011f_3694, 1);
    for (at, value) in [
        (0x011f_3de4, 0xa2abc0u32),
        (0x011f_3a84, 0xa2d690),
        (0x011f_39f4, 0xa2ab10),
        (0x011f_3964, 0xa2ab40),
        (0x011f_38d4, 0xa2a600),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_3765, 0x14);
    for (at, value) in [
        (0x011f_3cc4u32, 0xa2ab90u32),
        (0x011f_3b14, 0xa2d680),
        (0x011f_37b4, 0xa2d670),
        (0x011f_3844, 0xa2ac30),
    ] {
        e.mem.set_u32(at, value);
    }
    1
}

// Typed from 00a2bb90
/// A one-shot registration of the TCB position key tables (no Xbox PDB name): the first call (the
/// guard byte `011f3695` clear) stores the table entries, fills row (1, 3) of every table through
/// `00a2baa0` and answers 1; later calls answer 0.
pub fn register_tcb_position_key_tables(e: &mut Engine) -> u32 {
    if !guarded(e, 0x011f_3695) {
        return 0;
    }
    e.mem.set_u8(0x011f_3695, 1);
    for (at, value) in [
        (0x011f_3dd4, 0xa2bb00u32),
        (0x011f_3a74, 0xa2bb60),
        (0x011f_39e4, 0xa2ae10),
        (0x011f_3954, 0xa2af30),
        (0x011f_38c4, 0xa2a600),
    ] {
        e.mem.set_u32(at, value);
    }
    e.mem.set_u8(0x011f_3761, 0x4c);
    typed_call!(FAMILY, 0x00a2_baa0, store_tcb_position_key_row(e, 1, 3));
    1
}

/// The offset of a (row, column) pair: `(row * 6 + column) * 4`.
fn row_offset(row: u32, column: u32) -> u32 {
    row.wrapping_mul(3)
        .wrapping_mul(2)
        .wrapping_add(column)
        .wrapping_mul(4)
}

// Typed from 00a2aa50
/// Stores animation function-table entries for one (row, column) pair (`cdecl`; no Xbox PDB
/// name): the offset is `(row * 6 + column) * 4` into each table.
pub fn store_position_key_row(e: &mut Engine, row: u32, column: u32) {
    let at = row_offset(row, column);
    for (table, value) in [
        (0x011f_3d20u32, 0xa291e0u32),
        (0x011f_3c90, 0xa2a7f0),
        (0x011f_3c00, 0xa2a890),
        (0x011f_3b70, 0xa27470),
        (0x011f_3ae0, 0xa2a7e0),
        (0x011f_3780, 0xa29680),
        (0x011f_3810, 0xa2a940),
    ] {
        e.mem.set_u32(at.wrapping_add(table), value);
    }
}

// Typed from 00a2baa0
/// Stores animation function-table entries for one (row, column) pair (`cdecl`; no Xbox PDB
/// name): the offset is `(row * 6 + column) * 4` into each table.
pub fn store_tcb_position_key_row(e: &mut Engine, row: u32, column: u32) {
    let at = row_offset(row, column);
    for (table, value) in [
        (0x011f_3d20u32, 0xa2b6d0u32),
        (0x011f_3c90, 0xa2af70),
        (0x011f_3c00, 0xa2b050),
        (0x011f_3b70, 0xa2b130),
        (0x011f_3ae0, 0xa2ae90),
        (0x011f_3780, 0xa2b410),
        (0x011f_3810, 0xa2b850),
    ] {
        e.mem.set_u32(at.wrapping_add(table), value);
    }
}
