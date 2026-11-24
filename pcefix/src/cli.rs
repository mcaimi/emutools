//! pcefix - a tool for fixing brokern PCE/TG-16 Roms

use clap::Parser;
use std::path::{Path, PathBuf};

/// Cli Parser
#[derive(Parser, Debug)]
#[command(name = "pcefix", version, about)]
pub struct Cli {
    /// Path to the ROM dump to fix.
    #[arg(long, value_name = "FILENAME")]
    pub r#in: PathBuf,

    /// only inspect the file
    #[arg(long, default_value_t = false)]
    pub inspect: bool,

    /// Path to write the fixed ROM to.
    /// Default: `<name>.fixed<ext>` (e.g. `game.bin` -> `game.fixed.bin`).
    #[arg(long, value_name = "FILENAME")]
    pub out: Option<PathBuf>,
}

/// Build the default output path by inserting `.fixed` before the file
/// extension: `game.bin` -> `game.fixed.bin`, `game` -> `game.fixed`.
pub fn default_output_path(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| input.to_string_lossy().into_owned());
    let ext = input
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    input.with_file_name(format!("{stem}.fixed{ext}"))
}
