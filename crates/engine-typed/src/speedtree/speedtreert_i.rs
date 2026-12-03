//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`), native, ninth group:
//! the release of a tree's transient data, the file form of `LoadTree`, and the static refresh of
//! every tree's wind state.
//!
//! **Threads.** These run where the tree's geometry and public API run: on the loaders' task
//! threads and on main (see [`super`]): [`engine_core::typed::Threads::Both`]. **Floats.** None of
//! the three does float maths; they copy words, compare integers and move strings, so the x87 is
//! not involved.

use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::speedtreert_b::{branch_wind_method, frond_wind_method, leaf_wind_method};
use super::speedtreert_d::{shape_iterator_deref, word_iterator_next};
use super::speedtreert_g::set_error;
use super::FAMILY;

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree).
const ENGINE: u32 = 0x00;
const BRANCH_GEOMETRY: u32 = 0x04;
const LEAF_GEOMETRY: u32 = 0x08;
const WIND_ENGINE: u32 = 0x10;
const SIMPLE_BILLBOARD: u32 = 0x14;
const FROND_GEOMETRY: u32 = 0x60;

/// `CTreeEngine` +0x21: `m_bTransientDataIntact` (Xbox PDB; the offset agrees on the PC).
const ENGINE_TRANSIENT_DATA_INTACT: u32 = 0x21;

/// The static list of unique trees (`011f8bdc`, a `std::vector` of tree pointers) and the
/// critical section guarding it (`011f8bc4`), entered and left through their import slots.
const UNIQUE_TREES: u32 = 0x011f_8bdc;
const UNIQUE_TREES_LOCK: u32 = 0x011f_8bc4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// The checked iterator's constructor (`00b10430`) and `operator==` (`00b0eca0`).
const ITERATOR_CONSTRUCT: u32 = 0x00b1_0430;
const ITERATOR_EQUAL: u32 = 0x00b0_eca0;
/// The leaf geometry's wind update (`00b27820`).
const LEAF_WIND_UPDATE: u32 = 0x00b2_7820;
/// The function name the notifier reports under (the exe's C string).
const NAME_NOTIFY_ALL_TREES_OF_EVENT: u32 = 0x010a_5170;
/// The early-out message of the transient-data release (`010a49f4`).
const TRANSIENT_DATA_NOT_INTACT: u32 = 0x010a_49f4;
/// The engine's transient-data release (`00b2b940`).
const RELEASE_TRANSIENT_DATA: u32 = 0x00b2_b940;

/// The catch formats and the string calls the try blocks use: `IdvFormatString` (`00b18860`),
/// `std::string::_Tidy` (`0044a730`), and the two messages `"%s - failed [%s]"` and
/// `"%s - threw an unknown system exception"`.
const FORMAT_STRING: u32 = 0x00b1_8860;
const STRING_TIDY: u32 = 0x0044_a730;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;

/// `LoadTree`'s callees: the file finder (`cdecl`: the name, 0, 0x2800, 1), the memory form of
/// the load (`00b059e0`), the memory manager and its allocate/deallocate, the exception
/// constructor (`00ec78f1`), the CRT's `_errno` (`00ec85e3`) and `strerror` (`00ecdb42`), and
/// `_CxxThrowException` (`00ec7894`) with the thrown `std::exception`'s throw info (`0116f904`).
const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;
const MEMORY_FORM: u32 = 0x00b0_59e0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const EXCEPTION_CONSTRUCT: u32 = 0x00ec_78f1;
const ERRNO: u32 = 0x00ec_85e3;
const STRERROR: u32 = 0x00ec_db42;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const EXCEPTION_THROW_INFO: u32 = 0x0116_f904;

/// `LoadTree`'s messages: the three throws (`"CSpeedTreeRT::LoadTree - ..."`) and the two its
/// catch blocks report.
const WILL_NOT_OPEN_FORMAT: u32 = 0x010a_4a8c;
const EMPTY_FILE_FORMAT: u32 = 0x010a_4aac;
const SHORT_READ_FORMAT: u32 = 0x010a_4acc;
const LOAD_TREE_FAILED_FORMAT: u32 = 0x010a_4a6c;
const LOAD_TREE_UNKNOWN_MESSAGE: u32 = 0x010a_4a30;

/// What every catch block of the exe's public functions ends with: the words formatted into a
/// local `std::string` (`IdvFormatString`), the text given to `SetError` and the string destroyed.
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1c, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let characters = if e.mem.u32(text.addr().wrapping_add(0x18)) >= 0x10 {
            e.mem.u32(text.addr().wrapping_add(4))
        } else {
            text.addr().wrapping_add(4)
        };
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, characters));
        e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
    });
}

/// The two catch blocks of a public `CSpeedTreeRT` function, whose name is the C string `name`:
/// a `std::exception` is reported with its `what()` (virtual `+4`), anything else as unknown.
#[cold]
fn report_caught(e: &mut Engine, thrown: Thrown, name: u32) {
    match caught_as(e, thrown, STD_EXCEPTION_NAME) {
        Some(object) => {
            let what = e.vcall(object, 4, &args![]).u32();
            set_error_formatted(e, &[CAUGHT_FAILED_FORMAT, name, what]);
        }
        None => set_error_formatted(e, &[CAUGHT_UNKNOWN_FORMAT, name]),
    }
}

/// The exe's try states around `body`, reporting a caught exception through `SetError` and going
/// on to the continuation.
#[inline]
fn speedtree_try(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine)) {
    try_catch(e, body, |e, thrown| report_caught(e, thrown, name));
}

// Typed from 00b053e0
/// `CSpeedTreeRT::DeleteTransientData` (Xbox PDB): frees the engine's transient data
/// (`00b2b940`) while it is intact (`CTreeEngine` +0x21); otherwise reports through `SetError`.
pub fn delete_transient_data(e: &mut Engine, this: Ptr) {
    let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
    if e.mem.u8(engine.wrapping_add(ENGINE_TRANSIENT_DATA_INTACT)) != 0 {
        e.call(RELEASE_TRANSIENT_DATA, &args![engine]);
    } else {
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, TRANSIENT_DATA_NOT_INTACT));
    }
}

/// `strerror(errno)`: the message text of the last error.
fn last_error_text(e: &mut Engine) -> u32 {
    let code = e.call(ERRNO, &args![]).u32();
    let value = e.mem.u32(code);
    e.call(STRERROR, &args![value]).u32()
}

/// The message `format` (and the words after it) in a `std::string` (`IdvFormatString`), an
/// exception built from its text, the string destroyed, and the exception thrown; as
/// `LoadTree`'s own throw does, with the string's destruction before the throw.
fn throw_formatted(e: &mut Engine, format: &[u32]) -> ! {
    e.with_stack(0x1c, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let reserve = e.mem.u32(text.addr().wrapping_add(0x18));
        let characters = if reserve >= 0x10 {
            e.mem.u32(text.addr().wrapping_add(4))
        } else {
            text.addr().wrapping_add(4)
        };
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), characters);
            e.with_stack(0xc, |e, exception| {
                e.call(EXCEPTION_CONSTRUCT, &args![exception, slot]);
                e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
                e.call(CXX_THROW_EXCEPTION, &args![exception, EXCEPTION_THROW_INFO]);
            });
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

// Typed from 00b05420
/// `CSpeedTreeRT::LoadTree` (Xbox PDB), the file form: opens `filename` through the file finder
/// (`00afdf20`), asks the file object for its size (virtual `+0x28`), reads the whole file into a
/// buffer through the stream's own read word at `+8` of the object, not a virtual slot (`cdecl`:
/// the file, the buffer, the size, the address of a word holding 1, and 1; the file's position at
/// `+4` then moves on by the bytes read), loads the tree from the buffer (`00b059e0`), frees the
/// buffer and deletes the file (virtual `+0`, flag 1). A file that does not open, is empty or
/// reads short throws a `std::exception` with a formatted message. A null name loads nothing.
/// Returns whether the tree loaded.
///
/// Its catch blocks delete a file still open (virtual `+0`, flag 1), forget the buffer without
/// freeing it, and report through `SetError` under their own messages.
pub fn load_tree(e: &mut Engine, this: Ptr, filename: u32) -> u8 {
    let mut loaded = 0u8;
    // `[EBP-0x14]`: the file while it is open, what the catch blocks delete.
    let open_file = std::cell::Cell::new(0u32);
    try_catch(
        e,
        |e| {
            if filename != 0 {
                let file = e
                    .call(
                        FILE_FINDER_GET_FILE,
                        &args![filename, 0u32, 0x2800u32, 1u32],
                    )
                    .u32();
                open_file.set(file);
                if file != 0 {
                    let size = e.vcall(file, 0x28, &args![]).i32();
                    // The exe also tests `0 >= 0` here; it always holds.
                    if size > 0 {
                        let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
                        let read = e.with_stack(4, |e, flag| {
                            e.mem.set_u32(flag.addr(), 1);
                            // The stream's own read word at `+8` (not a virtual slot), called
                            // cdecl with the file first.
                            let read_word = e.mem.u32(file.wrapping_add(8));
                            e.call(read_word, &args![file, buffer, size, flag, 1u32])
                                .u32()
                        });
                        let position = e.mem.u32(file.wrapping_add(4)).wrapping_add(read);
                        e.mem.set_u32(file.wrapping_add(4), position);
                        if i32::from_ne_bytes(read.to_ne_bytes()) == size {
                            loaded = e
                                .call(
                                    MEMORY_FORM,
                                    &args![this, buffer, u32::from_ne_bytes(size.to_ne_bytes())],
                                )
                                .u8();
                            e.call(DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
                        } else {
                            let reason = last_error_text(e);
                            throw_formatted(
                                e,
                                &[
                                    SHORT_READ_FORMAT,
                                    read,
                                    u32::from_ne_bytes(size.to_ne_bytes()),
                                    filename,
                                    reason,
                                ],
                            );
                        }
                    } else {
                        let reason = last_error_text(e);
                        throw_formatted(e, &[EMPTY_FILE_FORMAT, filename, reason]);
                    }
                    e.vcall(file, 0, &args![1u32]);
                    open_file.set(0);
                } else {
                    let reason = last_error_text(e);
                    throw_formatted(e, &[WILL_NOT_OPEN_FORMAT, filename, reason]);
                }
            }
        },
        |e, thrown| {
            let file = open_file.get();
            if file != 0 {
                e.vcall(file, 0, &args![1u32]);
            }
            match caught_as(e, thrown, STD_EXCEPTION_NAME) {
                Some(object) => {
                    let what = e.vcall(object, 4, &args![]).u32();
                    set_error_formatted(e, &[LOAD_TREE_FAILED_FORMAT, what]);
                }
                None => set_error_formatted(e, &[LOAD_TREE_UNKNOWN_MESSAGE]),
            }
        },
    );
    loaded
}

// Typed from 00b08ec0
/// A static function (`cdecl`, one word; unnamed in the engine map) over every tree in the
/// shared list of unique trees (the vector at `011f8bdc`, under the critical section at
/// `011f8bc4`): with 0, a tree whose branch wind method is 1 gets the branch geometry
/// invalidated (`+0x12`), one whose frond wind method is 1 the frond geometry, and the leaf
/// geometry's `00b27820` runs unless the leaf wind method is not 1 and the rocking-leaves flag
/// is clear; with 1, `00b27820` runs on the leaf geometry and the simple billboard's valid byte
/// (`+0x30`) is cleared; any other value does nothing. The critical section is entered and left
/// inside the try states with no unwind action: a throw between them leaves it held.
pub fn notify_all_trees_of_event(e: &mut Engine, mode: i32) {
    speedtree_try(e, NAME_NOTIFY_ALL_TREES_OF_EVENT, |e| {
        e.call(ENTER_CRITICAL_SECTION, &args![UNIQUE_TREES_LOCK]);
        e.with_stack(0x18, |e, frame| {
            let begin = Ptr::<()>::new(frame.addr());
            let end = frame.addr() + 8;
            let first = e.global::<u32>(UNIQUE_TREES + 0x0c);
            e.call(ITERATOR_CONSTRUCT, &args![begin, first, UNIQUE_TREES]);
            loop {
                let last = e.global::<u32>(UNIQUE_TREES + 0x10);
                e.call(ITERATOR_CONSTRUCT, &args![end, last, UNIQUE_TREES]);
                if e.call(ITERATOR_EQUAL, &args![begin, end]).bool() {
                    break;
                }
                if mode == 0 {
                    let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                    let tree = Ptr::<()>::new(e.mem.u32(slot));
                    if typed_call!(FAMILY, 0x00b0_76c0, branch_wind_method(e, tree)) == 1 {
                        let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                        let tree = e.mem.u32(slot);
                        let geometry = e.mem.u32(tree.wrapping_add(BRANCH_GEOMETRY));
                        e.mem.set_u8(geometry.wrapping_add(0x12), 0);
                    }
                    let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                    let tree = Ptr::<()>::new(e.mem.u32(slot));
                    if typed_call!(FAMILY, 0x00b0_78e0, frond_wind_method(e, tree)) == 1 {
                        let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                        let tree = e.mem.u32(slot);
                        let geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
                        e.mem.set_u8(geometry.wrapping_add(0x12), 0);
                    }
                    let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                    let tree = Ptr::<()>::new(e.mem.u32(slot));
                    let mut run = typed_call!(FAMILY, 0x00b0_74f0, leaf_wind_method(e, tree)) == 1;
                    if !run {
                        let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                        let tree = e.mem.u32(slot);
                        let wind = e.mem.u32(tree.wrapping_add(WIND_ENGINE));
                        run = e.mem.u8(wind.wrapping_add(0x14)) != 0;
                    }
                    if run {
                        let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                        let tree = e.mem.u32(slot);
                        let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
                        e.call(LEAF_WIND_UPDATE, &args![leaf_geometry]);
                    }
                } else if mode == 1 {
                    let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                    let tree = e.mem.u32(slot);
                    let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
                    e.call(LEAF_WIND_UPDATE, &args![leaf_geometry]);
                    let slot = typed_call!(FAMILY, 0x00b0_ebb0, shape_iterator_deref(e, begin));
                    let tree = e.mem.u32(slot);
                    let billboard = e.mem.u32(tree.wrapping_add(SIMPLE_BILLBOARD));
                    e.mem.set_u8(billboard.wrapping_add(0x30), 0);
                }
                typed_call!(FAMILY, 0x00b0_ec20, word_iterator_next(e, begin));
            }
        });
        e.call(LEAVE_CRITICAL_SECTION, &args![UNIQUE_TREES_LOCK]);
    });
}
