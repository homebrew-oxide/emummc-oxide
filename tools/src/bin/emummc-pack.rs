// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2019 m4xw <m4x@m4xw.net>
// Copyright (c) 2019 Atmosphere-NX

//! Writes `emummc.kip`, `emummc_unpacked.kip` and `emummc.kipm`.

#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use ams_pack::{Error, read, write};
use emummc_tools::Files;

fn main() -> ExitCode {
    emummc_tools::run(|arguments| {
        let [elf, description, folder] = arguments else {
            return Err(Error::new("usage: emummc-pack <elf> <json> <folder>"));
        };
        let files = Files::new(&read(Path::new(elf))?, &read(Path::new(description))?)?;
        let folder = Path::new(folder);
        write(&folder.join("emummc.kip"), &files.kip)?;
        write(&folder.join("emummc_unpacked.kip"), &files.unpacked)?;
        write(&folder.join("emummc.kipm"), &files.kipm)
    })
}
