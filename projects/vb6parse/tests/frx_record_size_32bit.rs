//! Resource records whose 32-bit size field points far past the end of the file.
//!
//! The size fields of `.frx` / `.ctx` records are read as `u32` and added to offsets as
//! `usize`. On a 64-bit target the sum stays large, the record fails its bounds check and
//! the parser reports `OffsetOutOfBounds`. On a 32-bit target (`i686-pc-windows-gnu`,
//! `i686-pc-windows-msvc`) the same sum used to wrap around to a small offset: the scan
//! jumped backwards and the data slice had its start after its end, which panicked.
//!
//! The fixtures are synthetic. Each test must give the same result on 32-bit and 64-bit
//! targets: a normal parse error, no panic. To run them as 32-bit code, build with
//! `cargo test --target i686-pc-windows-gnu --test frx_record_size_32bit --no-run` and run
//! the test exe on Windows.

use vb6parse::FormResourceFile;
use vb6parse::errors::{ErrorKind, ResourceError};

fn parse(bytes: Vec<u8>) -> (usize, Vec<ErrorKind>) {
    let (file, failures) = FormResourceFile::parse("test.frx", bytes).unpack();
    let file = file.expect("a resource file result, even with failures");
    let kinds = failures.into_iter().map(|f| *f.kind).collect();
    (file.entry_count(), kinds)
}

fn is_offset_out_of_bounds(kind: &ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::Resource(ResourceError::OffsetOutOfBounds { .. })
    )
}

/// A record with a 4-byte header whose size field is `00 FF FF FF` (`0xFFFF_FF00`), placed
/// after `0x104` bytes of valid data. On 32-bit, `offset + 4 + 0xFFFF_FF00` wrapped to 8.
#[test]
fn four_byte_header_size_past_end_of_file() {
    let mut bytes = Vec::new();
    // A valid 4-byte header record of 0x100 bytes.
    bytes.extend_from_slice(&0x100u32.to_le_bytes());
    bytes.extend(std::iter::repeat_n(b'a', 0x100));
    // The broken record at offset 0x104.
    bytes.extend_from_slice(&[0x00, 0xFF, 0xFF, 0xFF]);
    bytes.extend_from_slice(b"abcdefgh");

    let (entries, failures) = parse(bytes);
    assert_eq!(entries, 1, "only the valid record is an entry");
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(is_offset_out_of_bounds(&failures[0]), "{failures:?}");
}

/// A record with a 12-byte header (`lt\0\0` signature) whose two size fields agree
/// (`0xFFFF_FFFF - 8 = 0xFFFF_FFF7`) but point past the end of the file. On 32-bit,
/// `12 + 0xFFFF_FFF7` wrapped to 3.
#[test]
fn twelve_byte_header_size_past_end_of_file() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    bytes.extend_from_slice(b"lt\0\0");
    bytes.extend_from_slice(&0xFFFF_FFF7u32.to_le_bytes());
    bytes.extend_from_slice(b"data");

    let (entries, failures) = parse(bytes);
    assert_eq!(entries, 0);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(is_offset_out_of_bounds(&failures[0]), "{failures:?}");
}

/// A 12-byte header whose first size field is below 8. `size_1 - 8` underflowed: in a
/// debug build that panicked on every target, and on 32-bit release builds it could equal
/// the second field (here `0xFFFF_FFF8`) and pass the consistency check.
#[test]
fn twelve_byte_header_first_size_below_header_length() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(b"lt\0\0");
    bytes.extend_from_slice(&0xFFFF_FFF8u32.to_le_bytes());
    bytes.extend_from_slice(b"data");

    let (entries, failures) = parse(bytes);
    assert_eq!(entries, 0);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(
        matches!(
            failures[0],
            ErrorKind::Resource(ResourceError::SizeMismatch { .. })
        ),
        "{failures:?}"
    );
}
