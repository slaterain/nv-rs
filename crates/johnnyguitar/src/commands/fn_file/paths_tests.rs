//! Tests of the path check the file commands make before the game opens a script's path.

use super::*;

/// Paths inside the game's folder pass, a `..` that comes back down included.
#[test]
fn paths_inside_the_folder_pass() {
    for path in [
        &b"textures\\clutter\\food\\apple.dds"[..],
        b"Data\\Music\\Special\\MainTitle.mp3",
        b"fx/npc/x.wav",
        b"textures\\a\\..\\b.dds",
        b".\\textures\\x.dds",
        b"textures\\\\x.dds",
        b"textures\\icon.dds",
    ] {
        assert!(confined(path), "{}", String::from_utf8_lossy(path));
    }
}

/// Absolute paths, drives, streams, UNC paths, `..` past the start, dot-only parts and device
/// names are refused.
#[test]
fn escapes_and_devices_are_refused() {
    for path in [
        &b"\\Windows\\win.ini"[..],
        b"/etc/passwd",
        b"\\\\server\\share\\x.dds",
        b"C:\\Windows\\win.ini",
        b"Z:x.dds",
        b"textures\\x.dds:stream",
        b"..\\x.dds",
        b"textures\\..\\..\\FalloutNV.exe",
        b"textures/../../x",
        b"Data\\..\\..\\..\\outside\\secret.txt",
        b"textures\\...\\x.dds",
        b"textures\\.. \\x.dds",
        b"textures\\NUL",
        b"textures\\nul.dds",
        b"textures\\CON\\x.dds",
        b"textures\\con.dds\\..\\x.dds",
        b"textures\\com1",
        b"textures\\lpt\xb9.dds",
    ] {
        assert!(!confined(path), "{}", String::from_utf8_lossy(path));
    }
}
