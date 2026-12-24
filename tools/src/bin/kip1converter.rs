// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2019 m4xw <m4x@m4xw.net>
// Copyright (c) 2019 Atmosphere-NX

//! Writes the memory image of an initial process, and its capabilities into
//! `emummc.caps` in the current folder. hekate takes the two files as one, with
//! the capabilities first.

#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use ams_pack::{Error, kip, read, write};

fn main() -> ExitCode {
    emummc_tools::run(|arguments| {
        let [kip, data] = arguments else {
            return Err(Error::new("usage: kip1converter <kip> <data>"));
        };
        let (image, capabilities) = kip::flatten(&read(Path::new(kip))?)?;
        write(Path::new(data), &image)?;
        write(Path::new("emummc.caps"), &capabilities)
    })
}
