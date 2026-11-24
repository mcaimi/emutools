//! pcefix - a tool for fixing broken PCE/TG16 Roms

// constants
pub const ROM_HEADER_SIZE: usize = 0x200;
pub const ROM_HEADER_MAGIC: &[u8] = b"\x30\x01\x00\x00\x00\x00\x00\x00\xaa\xbb\x02";
pub const NEC_BYTESTRING: &[u8] = b"\x4e\x45\x43"; // "NEC"
