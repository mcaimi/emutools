//! pcefix - a tool for fixing broken PCE/TG-16 Roms
//! I/O module
//!

use std::io;
use std::fs;
use std::path::Path;

/// Read the whole ROM dump into memory.
pub fn read_rom(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("failed to read input '{}': {e}", path.display()),
        )
    })
}

/// Write the fixed ROM dump to disk.
pub fn write_rom(path: &Path, rom: &[u8]) -> io::Result<()> {
    fs::write(path, rom).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("failed to write output '{}': {e}", path.display()),
        )
    })
}
