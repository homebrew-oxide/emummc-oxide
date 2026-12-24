# emummc-oxide

[![Sponsor](https://img.shields.io/badge/Sponsor-DevYukine-EA4AAA?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/DevYukine)

emummc-oxide redirects the internal storage of the Nintendo Switch to the SD card, a Rust rewrite of [emuMMC](https://github.com/m4xw/emuMMC).

**Do not use it with a console that you want to keep.** It is in development and has not run on one.

The program is there, with a partition or files on the SD card as storage. The files for hekate are not there.

## Development

Install [rustup](https://rustup.rs/), which reads `rust-toolchain.toml`. Put [atmosphere-oxide](https://github.com/homebrew-oxide/atmosphere-oxide) in the same folder as this repository, because the program uses its libraries through paths.

```sh
cargo test
```

The tests run on your computer and need no console.

## License

[GPL-2.0-only](LICENSE), the license of emuMMC. [NOTICE](NOTICE) names the upstream version.

## Acknowledgments

The design and behavior come from [emuMMC](https://github.com/m4xw/emuMMC) by m4xw, CTCaer and its contributors.
