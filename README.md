# emummc-oxide

[![Sponsor](https://img.shields.io/badge/Sponsor-DevYukine-EA4AAA?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/DevYukine)

emummc-oxide redirects the internal storage of the Nintendo Switch to the SD card, a Rust rewrite of [emuMMC](https://github.com/m4xw/emuMMC).

[Features](#supported-features) · [Install](#install) · [Quick start](#quick-start) · [Settings](#settings) · [Differences](#differences-from-emummc)

**Do not use it with a console that you want to keep.** It is in development and has not run on one. Tests on a computer cover the search for the image and the changes of the system code. The driver for the SD card inside the running system is untested.

## Supported features

| Area | What is there |
|---|---|
| System versions | 1.0.0 to 23.6.0, one program for all |
| Consoles | Erista and Mariko |
| Storage | A partition of the SD card, or files in a folder, split or not |
| File systems | FAT12, FAT16, FAT32, exFAT |
| `Nintendo` folder | Any other folder of the SD card in its place |
| Boot loaders | Atmosphere and hekate |

## Install

You need [rustup](https://rustup.rs/). It reads `rust-toolchain.toml` and installs the nightly toolchain that the project names.

The program uses the libraries of atmosphere-oxide through paths and has no copies of them. The tools that pack it also need libnx-oxide. So put all three repositories in the same folder:

```sh
git clone https://github.com/homebrew-oxide/libnx-oxide
git clone https://github.com/homebrew-oxide/atmosphere-oxide
git clone https://github.com/homebrew-oxide/emummc-oxide
```

## Quick start

```sh
# Build the three files
./build.sh
```

Copy the file for your boot loader to the SD card:

| File | Place on the SD card |
|---|---|
| `emummc.kipm` | `/bootloader/sys/emummc.kipm`, for hekate |
| `emummc_unpacked.kip` | `/atmosphere/emummc.kip`, for Atmosphere |
| `emummc.kip` | None. It is compressed, and the boot loader of Atmosphere refuses that. |

A release that [atmosphere-oxide](https://github.com/homebrew-oxide/atmosphere-oxide) builds contains the program already.

## Settings

The boot loader reads them from `/emummc/emummc.ini` and hands them over. The section is `[emummc]`, and the names and the layout of the images are those of emuMMC.

| Option | Use it to |
|---|---|
| `enabled` | Turn the redirection on with `1` |
| `sector` | Set the first sector of the partition with the image, in hexadecimal |
| `path` | Set the folder of an image in files, if there is no `sector` |
| `id` | Number the image, in hexadecimal |
| `nintendo_path` | Set the folder that replaces `Nintendo`. The default is `emummc/Nintendo_` and the `id` with four digits. |

The folder in `path` has a folder `eMMC` with the files `BOOT0`, `BOOT1` and `00`. A split image goes on with `01`, `02` and so on, up to `31`.

## Tools

| Command | Use it to |
|---|---|
| `cargo pack <elf> program/emummc.json <folder>` | Pack a program that is already built |
| `cargo run -p emummc-tools --bin kip1converter <kip> <data>` | Write the memory of a KIP to a file, and its permissions to `emummc.caps` |
| `cargo run -p emummc-tools --bin fs_ida_nintendo_folder_xref_formatter < list.txt` | Turn references that IDA lists into a row of the table of offsets |

## Differences from emuMMC

| emuMMC | Here |
|---|---|
| A request past the end of a file succeeds without all of its data | It is an error |
| A request that is larger than its buffer goes past the buffer | It is an error |
| Code of an unknown system version is changed anyway | The console restarts with an error report, before the system runs |
| The files of an image get the date January 1, 2020 | They keep their date, and the folder is not written while the system uses the card, too |
| A file can have 511 pieces on the card | All files together can have 17,408 |

Binary patches for the original program do not fit this one.

## Development

```sh
cargo test
```

The tests run on your computer and need no console.

## Built with

- **Rust** nightly with `build-std`, and **bytemuck**.
- **atmosphere-oxide** for the SD card, the file systems, system calls and packing.

## Contributing

Issues are welcome, and so are changes with a test. Run `cargo test` first. Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org/).

## License

[GPL-2.0-only](LICENSE), the license of emuMMC. [NOTICE](NOTICE) names the upstream version.

## Acknowledgments

The design and behavior come from [emuMMC](https://github.com/m4xw/emuMMC) by m4xw, with file based images and the SD card driver by CTCaer. It builds on [Atmosphere](https://github.com/Atmosphere-NX/Atmosphere) by SciresM and hexkyz, hekate by naehrwert, the KIP injection by jakibaki, and libnx by switchbrew and devkitPro.
