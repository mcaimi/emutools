# pceswap

A tool for fixing broken (e.g. bitmirrored dumps) PC Engine ROM dumps.

Written in Rust; the only dependency is [clap](https://crates.io/crates/clap) for command line parsing.

## Bit-level mirroring (byte reversal)

### TG-16 data bus wiring

The TurboGrafx-16 uses the identical 38-pin HuCard connector as the PC Engine,
but the eight data lines are wired in **reverse order** (D7…D0 instead of
D0…D7) via the board traces between the slot and the CPU. This was Hudson's
de-facto region lock:

- No changes to HuCard manufacturing were needed.
- No software check is involved; the CPU cannot detect its region.
- A purely passive adapter bridges the two regions.

Because of this, the logical byte the CPU must see is constant, but the
physical bit-pattern stored in the ROM differs by region:

- On a Japanese PC Engine, ROM content matches what the CPU reads directly.
- On a western TurboGrafx-16, each byte is stored **pre-mirrored** so that
  after traversing the reversed wiring, the CPU still sees correct data.

### fix

Reverse each byte of the western ROM. Simple as that.

- The reversal is **within each 8-bit byte only**; byte order and address
  order are untouched.
- Headers are not mirrored, so no fix is applied there.
- Fully reversible and lossless.

Examples:

| Original | Binary | Bit-reversed | Binary |
| --- | --- | --- | --- |
| $C0 | 11000000 | $03 | 00000011 |
| $A7 | 10100111 | $E5 | 11100101 |

## Usage

```text
pceswap --in <FILENAME> [--out <FILENAME>]
```

- `--in <FILENAME>` (required): path to the ROM dump to fix.
- `--inspect` (optional): require only rom inspection, do not transform
- `--out <FILENAME>` (optional): path for the fixed dump. Defaults to
  `<name>.fixed<ext>` (e.g. `game.bin` -> `game.fixed.bin`).

## Building

```sh
cargo build --release
```
