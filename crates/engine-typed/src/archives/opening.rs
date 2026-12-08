//! Opening the archives: `ArchiveManager::OpenMasterArchives` (`00af4550`), which opens the master
//! list and each loaded plugin's archive, and `ArchiveManager::OpenArchive` (`00af4be0`), which
//! opens one and puts it in the archive list by its name's rank.

use super::lookup::{add_ref, release};
use super::settings::{INVALIDATION_FILE, MASTER_LIST};
use super::FAMILY;
use engine_core::{args, typed_call, Engine, Ptr};

use crate::crt;

/// The memory manager (`011f6238`) and its allocate (`00aa3e40`, thiscall: size) and deallocate
/// (`00aa4060`, thiscall: block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// Whether archives are opened at all (`011acdf8`, a byte).
const ARCHIVES_ON: u32 = 0x011a_cdf8;
/// The archive list's first node (`011f8160`); each node is `(archive, next)`, 8 bytes.
const ARCHIVE_LIST: u32 = 0x011f_8160;
const NODE_SIZE: u32 = 8;
const NODE_NEXT: u32 = 4;
/// The archive type extensions (`011ace08`): `TYPE_COUNT` entries of `char[4]` and the type.
const TYPE_TABLE: u32 = 0x011a_ce08;
const TYPE_ENTRY_SIZE: u32 = 8;
const TYPE_COUNT: u32 = 0x1a;
/// The archive of each type bit (`011f8190`, the first row of `NiPointer`s) and the buffer size
/// each type's archive gets at least (`011aced8`), for `TYPE_BITS` bits.
const ARCHIVE_OF_TYPE: u32 = 0x011f_8190;
const TYPE_BUFFER_SIZES: u32 = 0x011a_ced8;
const TYPE_BITS: u32 = 9;
/// The size of the master list's block, and of the paths and the line read.
const MASTER_LIST_SIZE: u32 = 0x8000;
const PATH_SIZE: u32 = 0x104;
/// `"%sPlugins.txt"`, `""`, `"r"`, `".esp"`, `".esm"`, `".bsa"`, `"Data\\"`, `", "`, and the
/// delimiters of the first and later names (each `","`).
const TEXT_PLUGINS_FORMAT: u32 = 0x010a_436c;
const TEXT_EMPTY: u32 = 0x010a_433b;
const TEXT_READ_MODE: u32 = 0x010a_437c;
const TEXT_ESP: u32 = 0x010a_4380;
const TEXT_ESM: u32 = 0x010a_4388;
const TEXT_BSA: u32 = 0x010a_4390;
const TEXT_DATA: u32 = 0x010a_4398;
const TEXT_COMMA_SPACE: u32 = 0x010a_43a0;
const TEXT_COMMA_FIRST: u32 = 0x010a_43a4;
const TEXT_COMMA_NEXT: u32 = 0x010a_43a8;
/// The names that rank a new archive (`"Fallo"`, `"DeadM"`, `"Hones"`, `"Lones"`, `"OldWo"`,
/// `"Updat"`), the same names as tested on a listed one, and the two warnings.
const RANK_NAMES: [u32; 6] = [
    0x010a_43ac,
    0x010a_43b4,
    0x010a_43bc,
    0x010a_43c4,
    0x010a_43cc,
    0x010a_43d4,
];
const LISTED_RANK_NAMES: [u32; 6] = [
    0x010a_442c,
    0x010a_4434,
    0x010a_443c,
    0x010a_4444,
    0x010a_444c,
    0x010a_4454,
];
const TEXT_UNRANKED: u32 = 0x010a_43dc;
const TEXT_UNNAMED: u32 = 0x010a_4404;
/// The rank of an archive none of the names fits.
const UNRANKED: i32 = 6;
/// Imports: `GetTickCount`.
const GET_TICK_COUNT: u32 = 0x00fd_f060;
/// `sprintf_s` (cdecl: buffer, size, format, ...), `strstr` (cdecl) and the warning (cdecl:
/// format, ...).
const SPRINTF_S: u32 = 0x0040_6d00;
const STRSTR: u32 = 0x00ec_7750;
const WARNING: u32 = 0x005b_5e40;
/// `00afd1b0` (thiscall on an `NiPointer<Archive>`: archive): its assignment.
const ASSIGN_ARCHIVE_POINTER: u32 = 0x00af_d1b0;
/// The file finder (`011f81dc`); the opening asks its lookup (`00afe0d0`) with flags 1, any type.
const FILE_FINDER: u32 = 0x011f_81dc;
const FINDER_FLAGS: u32 = 1;
const ANY_TYPE: u32 = u32::MAX;
/// The file cache singleton (`00aff100`) is the object whose `00b011b0` (thiscall: path) says
/// whether a path is redirected, and whose vtable +0x18 (path, out) redirects it.
const IS_REDIRECTED: u32 = 0x00b0_11b0;
const REDIRECT_SLOT: u32 = 0x18;
/// The Gamebryo allocation (`00aa13e0`, cdecl: size) of an `Archive` (0x1d0 bytes), and the
/// buffer size its constructor (`00af7eb0`) gives it.
const GAMEBRYO_ALLOCATE: u32 = 0x00aa_13e0;
const ARCHIVE_SIZE: u32 = 0x1d0;
const ARCHIVE_BUFFER_SIZE: u32 = 0x40000;
/// The list's insertion before a node (`00afc880`) and at its end (`00afcc10`), each thiscall on
/// a node with a pointer to an `NiPointer<Archive>`.
const INSERT_BEFORE: u32 = 0x00af_c880;
const APPEND: u32 = 0x00af_cc10;
/// The deleting destructor's slot.
const DELETING_DESTRUCTOR_SLOT: u32 = 0;
/// `Archive` fields: `m_uiBufferAllocSize` (+0x10), `m_bGood` (+0x2c), `BSFile`'s `pFileName`
/// (+0x44), the `NiRefObject` part (+0x158, `m_uiRefCount` at +0x15c), `iArchiveType` (+0x180) and
/// `cArchiveFlags` (+0x1b4, bit 0: invalid).
const BUFFER_ALLOC_SIZE: u32 = 0x10;
const GOOD: u32 = 0x2c;
const FILE_NAME: u32 = 0x44;
const ARCHIVE_TYPE: u32 = 0x180;
const ARCHIVE_FLAGS: u32 = 0x1b4;
const INVALID: u8 = 1;

/// The frame of `00af4550`: the master list's `strtok_s` context, the `FILE`, the path of
/// `Plugins.txt`, a plugin's archive path and the line read.
const MASTER_FRAME: u32 = 0x320;
const LIST_SLOT: u32 = 0;
const FILE_SLOT: u32 = 4;
const PLUGINS_PATH: u32 = 8;
const PLUGIN_ARCHIVE: u32 = 0x10c;
const LINE: u32 = 0x210;
/// The frame of `00af4be0`: the path found, the path opened and the `NiPointer` handed to the list.
const OPEN_FRAME: u32 = 0x20c;
const FOUND: u32 = 0;
const OPENED: u32 = 0x104;
const TEMPORARY: u32 = 0x208;

pub(super) fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32()
}

pub(super) fn strlen(e: &mut Engine, text: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text))
}

pub(super) fn strcpy_s(e: &mut Engine, to: u32, size: u32, from: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, Ptr::new(to), size, Ptr::new(from))
    );
}

pub(super) fn strcat_s(e: &mut Engine, to: u32, size: u32, from: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_6bd2,
        crt::string::strcat_s(e, to, size, from)
    );
}

pub(super) fn strtok_s(e: &mut Engine, text: u32, delimiters: u32, context: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_c5f8,
        crt::stdio_b::strtok_s(e, Ptr::new(text), Ptr::new(delimiters), Ptr::new(context))
    );
}

fn strstr(e: &mut Engine, text: u32, part: u32) -> u32 {
    e.call(STRSTR, &args![text, part]).u32()
}

/// The address of type entry `index`.
fn type_entry(index: u32) -> u32 {
    TYPE_TABLE + index * TYPE_ENTRY_SIZE
}

/// The type table sorted by extension (selection sort with `_stricmp`).
fn sort_types(e: &mut Engine) {
    for index in 0..TYPE_COUNT - 1 {
        let mut smallest = index;
        for other in index + 1..TYPE_COUNT {
            let (a, b) = (type_entry(other), type_entry(smallest));
            if typed_call!(crt::FAMILY, 0x00ec_68e4, crt::string::stricmp(e, a, b)) < 0 {
                smallest = other;
            }
        }
        if index != smallest {
            let (a, b) = (type_entry(index), type_entry(smallest));
            let (name, kind) = (e.mem.u32(a), e.mem.u32(a + 4));
            let (other_name, other_kind) = (e.mem.u32(b), e.mem.u32(b + 4));
            e.mem.set_u32(a, other_name);
            e.mem.set_u32(a + 4, other_kind);
            e.mem.set_u32(b, name);
            e.mem.set_u32(b + 4, kind);
        }
    }
}

/// Appends to the master list at `*list_slot` the archive of each plugin line of the open
/// `Plugins.txt` whose archive exists under `Data\`.
fn append_plugin_archives(e: &mut Engine, frame: u32) {
    let (list_slot, file_slot) = (frame + LIST_SLOT, frame + FILE_SLOT);
    let (archive_path, line) = (frame + PLUGIN_ARCHIVE, frame + LINE);
    loop {
        let file = e.mem.u32(file_slot);
        if typed_call!(
            crt::FAMILY,
            0x00ec_dacc,
            crt::stdio_b::feof(e, Ptr::new(file))
        ) != 0
        {
            return;
        }
        let file = e.mem.u32(file_slot);
        typed_call!(
            crt::FAMILY,
            0x00ec_c104,
            crt::stdio_b::fgets(e, Ptr::new(line), PATH_SIZE as i32, Ptr::new(file))
        );
        if matches!(e.mem.u8(line), b'#' | 0 | b'\n') {
            continue;
        }
        let mut extension = strstr(e, line, TEXT_ESP);
        if extension == 0 {
            extension = strstr(e, line, TEXT_ESM);
        }
        if extension == 0 {
            continue;
        }
        let room = PATH_SIZE.wrapping_sub(extension.wrapping_sub(line));
        strcpy_s(e, extension, room, TEXT_BSA);
        strcpy_s(e, archive_path, PATH_SIZE, TEXT_DATA);
        strcat_s(e, archive_path, PATH_SIZE, line);
        if typed_call!(
            crt::FAMILY,
            0x00ec_bf05,
            crt::stdio::access(e, Ptr::new(archive_path), 0)
        ) == -1
        {
            continue;
        }
        let list = e.mem.u32(list_slot);
        let before_end = list.wrapping_add(strlen(e, list)).wrapping_sub(2);
        if e.mem.u8(before_end) == b'\n' {
            let list = e.mem.u32(list_slot);
            let before_end = list.wrapping_add(strlen(e, list)).wrapping_sub(2);
            e.mem.set_u8(before_end, 0);
        }
        let list = e.mem.u32(list_slot);
        strcat_s(e, list, PATH_SIZE, TEXT_COMMA_SPACE);
        let list = e.mem.u32(list_slot);
        strcat_s(e, list, PATH_SIZE, line);
    }
}

/// `archive` made the archive of each of its type bits that has none, its buffer grown to that
/// type's size.
fn assign_types(e: &mut Engine, archive: u32) {
    for kind in 0..TYPE_BITS {
        let types = u32::from(e.mem.u16(archive.wrapping_add(ARCHIVE_TYPE)));
        let slot = ARCHIVE_OF_TYPE + kind * 4;
        if types & (1 << kind) & 0xffff == 0 || e.mem.u32(slot) != 0 {
            continue;
        }
        e.call(ASSIGN_ARCHIVE_POINTER, &args![slot, archive]);
        let wanted = e.mem.u32(TYPE_BUFFER_SIZES + kind * 4);
        if wanted > e.mem.u32(archive.wrapping_add(BUFFER_ALLOC_SIZE)) {
            let wanted = e.mem.u32(TYPE_BUFFER_SIZES + kind * 4);
            typed_call!(
                FAMILY,
                0x00af_fd80,
                super::files::set_buffer_size(e, Ptr::new(archive), wanted)
            );
        }
    }
}

// Typed from 00af4550
/// `ArchiveManager::OpenMasterArchives` (Xbox PDB; no arguments): whether every archive of the
/// master list and of the plugins in `Plugins.txt` opened. Reads `011acdf8`, `011f8158`,
/// `011f815c`, the type table `011ace08` (sorted in place), `011f8190` and `011aced8`.
pub fn open_master_archives(e: &mut Engine) -> bool {
    let mut opened_all = true;
    if e.mem.u8(ARCHIVES_ON) == 0 {
        return opened_all;
    }
    let invalidation = e.mem.u32(INVALIDATION_FILE);
    typed_call!(
        FAMILY,
        0x00af_5ab0,
        super::invalidation::read_file(e, Ptr::new(invalidation))
    );
    sort_types(e);
    let _start = e.call(GET_TICK_COUNT, &args![]).u32();
    e.with_stack(MASTER_FRAME, |e, frame| {
        let frame = frame.addr();
        let (list_slot, file_slot) = (frame + LIST_SLOT, frame + FILE_SLOT);
        let plugins_path = frame + PLUGINS_PATH;
        let list = allocate(e, MASTER_LIST_SIZE);
        e.mem.set_u32(list_slot, list);
        let master = e.mem.u32(MASTER_LIST);
        strcpy_s(e, list, MASTER_LIST_SIZE, master);
        e.call(
            SPRINTF_S,
            &args![plugins_path, PATH_SIZE, TEXT_PLUGINS_FORMAT, TEXT_EMPTY],
        );
        e.mem.set_u32(file_slot, 0);
        typed_call!(
            crt::FAMILY,
            0x00ec_9a5e,
            crt::stdio_b::fopen_s(
                e,
                Ptr::new(file_slot),
                Ptr::new(plugins_path),
                Ptr::new(TEXT_READ_MODE)
            )
        );
        if e.mem.u32(file_slot) != 0 {
            append_plugin_archives(e, frame);
        }
        let block = e.mem.u32(list_slot);
        let mut name = e.mem.u32(list_slot);
        strtok_s(e, name, TEXT_COMMA_FIRST, list_slot);
        while e.mem.u8(name) != 0 {
            while matches!(e.mem.u8(name), b' ' | b'\t' | b'\n') {
                name = name.wrapping_add(1);
            }
            let archive = typed_call!(FAMILY, 0x00af_4be0, open_archive(e, Ptr::new(name), 0, 0));
            if archive != 0 {
                add_ref(e, archive);
                assign_types(e, archive);
            } else {
                opened_all = false;
            }
            name = e.mem.u32(list_slot);
            strtok_s(e, name, TEXT_COMMA_NEXT, list_slot);
            if archive != 0 {
                release(e, archive);
            }
        }
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    });
    let _end = e.call(GET_TICK_COUNT, &args![]).u32();
    opened_all
}

/// The rank of the archive `name`: the index of the first rank name it holds, else
/// [`UNRANKED`] with a warning.
fn rank_of(e: &mut Engine, name: u32) -> i32 {
    if name == 0 || strlen(e, name) == 0 {
        e.call(WARNING, &args![TEXT_UNNAMED]);
        return UNRANKED;
    }
    for (rank, text) in (0..).zip(RANK_NAMES) {
        if strstr(e, name, text) != 0 {
            return rank;
        }
    }
    e.call(WARNING, &args![TEXT_UNRANKED]);
    UNRANKED
}

/// Whether the listed archive's `name` ranks before an archive of `rank`, as the exe's thresholds
/// say (`OldWo` and `Updat` both before rank 4 and up).
fn ranks_before(e: &mut Engine, name: u32, rank: i32) -> bool {
    const AFTER: [i32; 6] = [i32::MIN, i32::MIN, 1, 2, 3, 3];
    for (text, after) in LISTED_RANK_NAMES.into_iter().zip(AFTER) {
        if strstr(e, name, text) != 0 && rank > after {
            return true;
        }
    }
    false
}

/// `archive` handed in an `NiPointer` temporary to `node`, or to the list's first node (read once
/// the reference is added): appended with `tail`, else put before the node.
fn insert(e: &mut Engine, temporary: u32, archive: u32, node: Option<u32>, tail: bool) {
    e.mem.set_u32(temporary, archive);
    if archive != 0 {
        add_ref(e, archive);
    }
    let node = node.unwrap_or_else(|| e.mem.u32(ARCHIVE_LIST));
    e.call(
        if tail { APPEND } else { INSERT_BEFORE },
        &args![node, temporary],
    );
    let held = e.mem.u32(temporary);
    if held != 0 {
        release(e, held);
    }
}

// Typed from 00af4be0
/// `ArchiveManager::OpenArchive` (Xbox PDB; cdecl: name, types, flag): opens the archive `name`
/// and puts it in the archive list (`011f8160`, made when missing) by its rank; answers it, or
/// null. A nonzero `types` replaces its `iArchiveType`. Reads `011acdf8` and the finder
/// `011f81dc`; tests the archive's `m_bGood` and `cArchiveFlags`, and each listed one's
/// `pFileName`.
pub fn open_archive(e: &mut Engine, name: Ptr, types: u16, flag: u8) -> u32 {
    if e.mem.u8(ARCHIVES_ON) == 0 {
        return 0;
    }
    let name = name.addr();
    e.with_stack(OPEN_FRAME, |e, frame| {
        let frame = frame.addr();
        let (found, opened, temporary) = (frame + FOUND, frame + OPENED, frame + TEMPORARY);
        strcpy_s(e, found, PATH_SIZE, name);
        let finder = e.mem.u32(FILE_FINDER);
        let located = finder != 0
            && typed_call!(
                FAMILY,
                0x00af_e0d0,
                super::finder::find(
                    e,
                    Ptr::new(finder),
                    Ptr::new(name),
                    Ptr::new(found),
                    FINDER_FLAGS,
                    ANY_TYPE
                )
            ) != 0;
        if !located {
            return 0;
        }
        let redirector = typed_call!(
            FAMILY,
            0x00af_f100,
            super::search_paths::file_cache_singleton(e)
        );
        if e.call(IS_REDIRECTED, &args![redirector, found]).bool() {
            let redirector = typed_call!(
                FAMILY,
                0x00af_f100,
                super::search_paths::file_cache_singleton(e)
            );
            e.vcall(redirector, REDIRECT_SLOT, &args![found, opened]);
        } else {
            strcpy_s(e, opened, PATH_SIZE, found);
        }
        let block = e.call(GAMEBRYO_ALLOCATE, &args![ARCHIVE_SIZE]).u32();
        let archive = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00af_7eb0,
                super::archive_object::construct(
                    e,
                    Ptr::new(block),
                    Ptr::new(opened),
                    ARCHIVE_BUFFER_SIZE,
                    0,
                    flag
                )
            )
            .addr()
        };
        if archive == 0
            || e.mem.u8(archive.wrapping_add(GOOD)) == 0
            || e.mem.u8(archive.wrapping_add(ARCHIVE_FLAGS)) & INVALID != 0
        {
            if archive != 0 {
                e.vcall(archive, DELETING_DESTRUCTOR_SLOT, &args![1u32]);
            }
            return 0;
        }
        if e.mem.u32(ARCHIVE_LIST) == 0 {
            let node = allocate(e, NODE_SIZE);
            if node != 0 {
                e.mem.set_u32(node, 0);
                let held = e.mem.u32(node);
                if held != 0 {
                    add_ref(e, held);
                }
                e.mem.set_u32(node + NODE_NEXT, 0);
            }
            e.mem.set_u32(ARCHIVE_LIST, node);
        }
        let rank = rank_of(e, name);
        if rank <= 0 {
            insert(e, temporary, archive, None, true);
        } else {
            let mut node = e.mem.u32(ARCHIVE_LIST);
            let mut placed = false;
            while node != 0 && e.mem.u32(node) != 0 {
                let listed_name = e.mem.u32(node).wrapping_add(FILE_NAME);
                placed = listed_name != 0
                    && strlen(e, listed_name) != 0
                    && ranks_before(e, listed_name, rank);
                if placed {
                    insert(e, temporary, archive, Some(node), false);
                    break;
                }
                node = e.mem.u32(node.wrapping_add(NODE_NEXT));
            }
            if !placed {
                insert(e, temporary, archive, None, false);
            }
        }
        if types != 0 {
            e.mem.set_u16(archive.wrapping_add(ARCHIVE_TYPE), types);
        }
        archive
    })
}
