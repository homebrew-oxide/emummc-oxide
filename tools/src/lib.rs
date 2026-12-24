// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2019 m4xw <m4x@m4xw.net>
// Copyright (c) 2019 Atmosphere-NX

//! The files that the boot loaders take, and a helper for the offsets of new
//! versions.

#![forbid(unsafe_code)]

mod xref;

use std::process::ExitCode;

use ams_pack::{Descriptor, Result, kip};

pub use xref::path_references;

/// One build of emuMMC in every form that a boot loader takes.
#[derive(Debug)]
pub struct Files {
    /// The initial process with compressed segments.
    pub kip: Vec<u8>,
    /// The same without compression, for Atmosphere.
    pub unpacked: Vec<u8>,
    /// The modification of an initial process, for hekate.
    pub kipm: Vec<u8>,
}

impl Files {
    pub fn new(elf: &[u8], description: &[u8]) -> Result<Self> {
        let kip = kip::from_elf(elf, &Descriptor::parse(description)?)?;
        Ok(Self {
            unpacked: kip::unpack(&kip)?,
            kipm: kipm(&kip)?,
            kip,
        })
    }
}

/// The capabilities of the process, and then its memory from the first page to
/// the last one.
pub fn kipm(kip: &[u8]) -> Result<Vec<u8>> {
    let (image, capabilities) = kip::flatten(kip)?;
    Ok([&capabilities[..], &image].concat())
}

/// Runs a program with its arguments and prints what went wrong.
pub fn run(program: impl FnOnce(&[String]) -> Result<()>) -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match program(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A process with one page of code, constants, variables and zeroed memory.
    fn sample() -> Vec<u8> {
        let mut kip = vec![0; 0x100];
        kip[..4].copy_from_slice(b"KIP1");
        for (index, (offset, size, packed)) in [
            (0, 4, 4),
            (0x1000, 3, 3),
            (0x2000, 2, 2),
            (0x3000, 0x1000, 0),
        ]
        .into_iter()
        .enumerate()
        {
            for (word, value) in [offset, size, packed].into_iter().enumerate() {
                let at = 0x20 + index * 0x10 + word * 4;
                kip[at..at + 4].copy_from_slice(&u32::to_le_bytes(value));
            }
        }
        kip[0x80..].fill(0xCA);
        kip.extend_from_slice(b"codeabcxy");
        kip
    }

    #[test]
    fn kipm_has_the_capabilities_and_then_whole_pages() {
        let kipm = kipm(&sample()).unwrap();
        assert_eq!(kipm.len(), 0x80 + 0x4000);
        let (capabilities, image) = kipm.split_at(0x80);
        assert!(capabilities.iter().all(|&byte| byte == 0xCA));
        for (offset, data) in [(0, "code"), (0x1000, "abc"), (0x2000, "xy"), (0x3000, "")] {
            let (start, rest) = image[offset..][..0x1000].split_at(data.len());
            assert_eq!(start, data.as_bytes());
            assert!(rest.iter().all(|&byte| byte == 0));
        }
    }

    #[test]
    fn damaged_files_are_refused() {
        let sample = sample();
        kipm(&sample[..sample.len() - 1]).unwrap_err();
        kipm(&sample[..0x80]).unwrap_err();
        kipm(&[&b"KIP2"[..], &sample[4..]].concat()).unwrap_err();
        // The boot loaders put the next process on the page after it.
        let mut odd = sample;
        odd[0x54] = 1;
        kipm(&odd).unwrap_err();
    }
}
