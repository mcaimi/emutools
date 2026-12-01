## EMU TOOLS

Little utilities for ROM dump management.

### smd2bin

This is a simple little tool I wrote ~15 years ago to convert Genesis/Megadrive SMD ROM Dumps (SuperMagicDrive, that was the common format a long time ago in the retrogame preservation community) into the more common and modern raw binary dump.

Today the SMD format is mostly dead anywhere online, but some very old dumps still exist in the wild. This tool is fairly old but still works!

#### Compile & install

    gcc -o /usr/local/bin/smd2bin smd_decode.c

#### Usage

    smd2bin -c <filename>.smd -o <outfile>.bin

### IPSPatch

Yet another IPS patcher. I know that there are tons upon tons of different (and better) patchers out there... but I was bored and I wrote my own.

#### Compile & install

    gcc -o /usr/local/bin/ips ipspatch.c

#### Usage

    ips -i <unpatched_rom_file.smc> -d <patched_rom_file.smc> -p <ips_patch_file.ips>

### PCEFix

Fix bit-mirrored TG-16 rom dumps to match the original PCEngine pinout.

#### Compile

    cargo build

#### Usage

    pcefix --in <rom.pce> --out <rom_fixed.pce>

## License

These tools are released under the GPLv3 license
