// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2019 m4xw <m4x@m4xw.net>
// Copyright (c) 2019 Atmosphere-NX

//! Reads the references to the path of the `Nintendo` folder, as IDA copies
//! them, and prints them for the table of offsets.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use ams_pack::Error;

fn main() -> ExitCode {
    emummc_tools::run(|_| {
        let list = std::io::read_to_string(std::io::stdin())
            .map_err(|error| Error::new(format!("the input is not readable: {error}")))?;
        println!("{}", emummc_tools::path_references(&list)?);
        Ok(())
    })
}
