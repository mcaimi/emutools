//! pcefix - a tool for fixing broken PCE/TG-16 Roms
//! Rom handling functions
//!
//! Read Roms, Read/Verify header, Verify Status, Swap byte endianness
//!

use crate::globals::{NEC_BYTESTRING, ROM_HEADER_MAGIC, ROM_HEADER_SIZE};

/// Check whether the ROM dump is headered by looking for the header magic
/// at the very beginning of the file.
pub fn is_headered(rom: &[u8]) -> bool {
    rom.starts_with(ROM_HEADER_MAGIC)
}

/// Split the ROM dump into its optional 512-byte header and the payload
/// that follows it. When the header magic is present the header bytes are
/// skipped (a truncated header is kept whole and the payload is empty);
/// otherwise the whole dump is the payload.
pub fn split_header(rom: &[u8]) -> (Option<&[u8]>, &[u8]) {
    if is_headered(rom) {
        let at = ROM_HEADER_SIZE.min(rom.len());
        (Some(&rom[..at]), &rom[at..])
    } else {
        (None, rom)
    }
}

/// Check whether the ROM payload has already been fixed by searching for
/// the "NEC" bytestring.
pub fn is_fixed(payload: &[u8]) -> bool {
    payload
        .windows(NEC_BYTESTRING.len())
        .any(|w| w == NEC_BYTESTRING)
}

/// Apply the fix: mirror every byte of the payload (MSB becomes LSB) and
/// prepend the header, if any, verbatim. The header is never mirrored.
pub fn fix_rom(header: Option<&[u8]>, payload: &[u8]) -> Vec<u8> {
    let mirrored = mirror_rom(payload);
    match header {
        Some(h) => [h, mirrored.as_slice()].concat(),
        None => mirrored,
    }
}

/// Mirror every byte of the ROM dump (MSB becomes LSB).
pub fn mirror_rom(rom: &[u8]) -> Vec<u8> {
    rom.iter().map(|b| b.reverse_bits()).collect()
}
