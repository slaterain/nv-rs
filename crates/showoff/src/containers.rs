//! ShowOff NVSE's copy of JIP LN NVSE's hash map (`SHOWOFF-NVSE/internal/containers.h`, "All from
//! JIP", with xNVSE's sizes from `memory_pool.h` and xNVSE's `StrHashCI` from `utility.cpp`), for
//! the order its walks list the aux timers and aux string maps in: the co-save writes them in it
//! and the timers count down in it. The map is `crates/jip`'s [`UnorderedMap`] (buckets of chains,
//! newest first, doubling when an insertion finds more entries than buckets); ShowOff's copy
//! differs from JIP LN 57.30's in its sizes (8 to 0x40000 buckets, [`align_bucket_count`],
//! [`MAX_BUCKETS`]) and its text hash ([`Name`]).
//!
//! JIP LN NVSE's code, under its GPL-3.0 licence (crate `NOTICE`).

pub use jip::containers::Key;

/// `MAP_DEFAULT_BUCKET_COUNT` (also the smallest, `AlignBucketCount`) and `MAP_MAX_BUCKET_COUNT`
/// (`memory_pool.h`).
pub const DEFAULT_BUCKETS: u32 = 8;
pub const MAX_BUCKETS: u32 = 0x4_0000;

/// ShowOff's map: JIP's, growing up to [`MAX_BUCKETS`].
pub type UnorderedMap<K, V> = jip::containers::UnorderedMap<K, V, MAX_BUCKETS>;

/// A map that makes `buckets` buckets (aligned, [`align_bucket_count`]) at its first insertion:
/// `UnorderedMap(numBuckets)`, whose `InsertKey` aligns the count there.
pub fn map<K: Key, V>(buckets: u32) -> UnorderedMap<K, V> {
    UnorderedMap::new(align_bucket_count(buckets))
}

/// A map of [`DEFAULT_BUCKETS`] (`operator[]` on a new key, `UnorderedMap()`).
pub fn default_map<K: Key, V>() -> UnorderedMap<K, V> {
    map(DEFAULT_BUCKETS)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/memory_pool.cpp:
// AlignBucketCount.
/// A bucket count: up to 8 is 8, from 0x40000 is 0x40000, between them the next power of two.
pub fn align_bucket_count(count: u32) -> u32 {
    if count <= DEFAULT_BUCKETS {
        return DEFAULT_BUCKETS;
    }
    if count >= MAX_BUCKETS {
        return MAX_BUCKETS;
    }
    let top = 31 - count.leading_zeros();
    if top == count.trailing_zeros() {
        count
    } else {
        2 << top
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp: StrHashCI.
/// xNVSE's hash of a text without case: from 0x1505, each byte up to the terminator, `A` to `Z`
/// read as `a` to `z` (`kCaseConverter`), added to the sum times 33.
pub fn str_hash_ci(text: &[u8]) -> u32 {
    text.iter()
        .take_while(|&&b| b != 0)
        .fold(0x1505u32, |h, &b| {
            h.wrapping_mul(33)
                .wrapping_add(u32::from(b.to_ascii_lowercase()))
        })
}

/// A `char*` key (a timer's, a string map's or a key's name): hashed without case
/// ([`str_hash_ci`]), the same as any key of the same hash (`HashedKey<char*>` keeps the first
/// spelling, `CopyString`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name(pub Vec<u8>);

impl Key for Name {
    fn hash(&self) -> u32 {
        str_hash_ci(&self.0)
    }
    fn same(&self, _: &Name, other_hash: u32) -> bool {
        self.hash() == other_hash
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp: StrEqualCI
// (`CmprLetters`).
/// Two texts of the same length whose bytes are equal or the same letter in the other case.
pub fn str_equal_ci(a: &[u8], b: &[u8]) -> bool {
    a.eq_ignore_ascii_case(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_counts_align_from_eight() {
        let a = align_bucket_count;
        assert_eq!(
            [
                a(0),
                a(4),
                a(8),
                a(9),
                a(16),
                a(17),
                a(0x3_ffff),
                a(0x4_0000),
                a(u32::MAX)
            ],
            [8, 8, 8, 16, 16, 32, 0x4_0000, 0x4_0000, 0x4_0000]
        );
    }

    /// The hash, worked out by hand for short texts: `h * 33 + c` from 0x1505, letters lowered.
    #[test]
    fn texts_hash_without_case() {
        assert_eq!(str_hash_ci(b""), 0x1505);
        assert_eq!(str_hash_ci(b"a"), 0x1505 * 33 + 0x61);
        assert_eq!(str_hash_ci(b"aB"), (0x1505 * 33 + 0x61) * 33 + 0x62);
        assert_eq!(str_hash_ci(b"Timer"), str_hash_ci(b"tIMER"));
        assert_eq!(str_hash_ci(b"ab\0cd"), str_hash_ci(b"ab"));
        assert_ne!(
            str_hash_ci(b"\xc1"),
            str_hash_ci(b"\xe1"),
            "only A to Z fold"
        );
    }

    #[test]
    fn names_compare_without_case_by_length() {
        assert!(str_equal_ci(b"*_Timer", b"*_tIMER"));
        assert!(!str_equal_ci(b"Timer", b"Timer2"));
        assert!(!str_equal_ci(b"[", b"{"), "only letters fold");
        assert!(str_equal_ci(b"", b""));
    }
}
