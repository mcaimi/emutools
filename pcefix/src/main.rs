//! pcefix — a tool for fixing broken PC Engine ROM dumps.

use std::io;

mod cli;
mod globals;
mod rom;
mod rom_io;

use clap::Parser;
use cli::{Cli, default_output_path};
use rom::{fix_rom, is_fixed, split_header};
use rom_io::{read_rom, write_rom};

// "decryption" main function
fn main() -> io::Result<()> {
    let cli = Cli::parse();

    // parameters
    let input = cli.r#in;
    let output = cli.out.unwrap_or_else(|| default_output_path(&input));

    // pipeline: read file -> header detection -> already-fixed check ->
    // mirror payload -> write
    let rom = read_rom(&input)?;

    // header detection: split off the optional 512-byte header
    let (header, payload) = split_header(&rom);
    let is_rom_fixed = is_fixed(payload);
    let rom_type = if header.is_some() { "headered"} else {"raw"};

    // print information
    println!("ROM: {}, TYPE: {}, FIXED: {}",
        input.display(), rom_type, is_rom_fixed
    );

    // already-fixed check on the payload only (header excluded)
    if is_rom_fixed {
        return Ok(());
    }

    // do not transform if only inspection is requested
    if !cli.inspect {
        println!("Fixing ROM payload: output: {}", output.display());
        println!("Performing Transformation");
        let fixed = fix_rom(header, payload);

        write_rom(&output, &fixed)?;
    }

    Ok(())
}
