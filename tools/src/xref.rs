// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2019 m4xw <m4x@m4xw.net>
// Copyright (c) 2019 Atmosphere-NX

use ams_pack::{Error, Result};

/// Where IDA loads the code of a program.
const IMAGE_BASE: u64 = 0x71_0000_0000;

struct Reference<'a> {
    offset: u32,
    instruction: &'a str,
    register: u8,
}

impl<'a> Reference<'a> {
    /// Reads `Up o sub_7100032C40+18 ADRP X8, #aNintendo@PAGE`.
    fn parse(line: &'a str) -> Option<Self> {
        let mut words = line.split_whitespace().skip(2);
        let place = words.next()?;
        let instruction = words.next()?;
        let register = words.next()?.strip_prefix('X')?.strip_suffix(',')?;

        let (function, distance) = place.split_once('+').unwrap_or((place, "0"));
        let function = u64::from_str_radix(function.strip_prefix("sub_")?, 16).ok()?;
        let distance = u64::from_str_radix(distance, 16).ok()?;
        let offset = function.checked_sub(IMAGE_BASE)?.checked_add(distance)?;
        Some(Self {
            offset: offset.try_into().ok()?,
            instruction,
            register: register.parse().ok()?,
        })
    }
}

/// Turns the references to a path, as IDA copies them from its list, into the
/// text for the table of offsets.
///
/// The first line has the names of the columns. After it, each `ADRP` is
/// followed by its `ADD`.
pub fn path_references(list: &str) -> Result<String> {
    let mut references = Vec::new();
    for (index, line) in list.lines().enumerate().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let reference = Reference::parse(line)
            .ok_or_else(|| Error::new(format!("line {} is not a reference", index + 1)))?;
        references.push(reference);
    }
    let (pairs, rest) = references.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(Error::new("the last reference has no partner"));
    }
    let paths = pairs.iter().map(|[adrp, add]| {
        let distance = add.offset.checked_sub(adrp.offset);
        match distance.and_then(|distance| u8::try_from(distance).ok()) {
            Some(distance) if adrp.instruction == "ADRP" && add.instruction == "ADD" => Ok(
                format!("path({}, {:#X}, {distance})", adrp.register, adrp.offset),
            ),
            _ => Err(Error::new(format!(
                "the reference at {:#X} is not an ADRP with its ADD",
                adrp.offset
            ))),
        }
    });
    let paths = paths.collect::<Result<Vec<_>>>()?;
    Ok(format!("&[{}]", paths.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "Direction\tType\tAddress\tText";

    fn list(lines: &[&str]) -> String {
        [&[HEADER], lines].concat().join("\r\n")
    }

    #[test]
    fn writes_the_row_of_the_table() {
        let text = list(&[
            "Up\to\tsub_7100032C40+18\tADRP            X8, #aNintendo@PAGE",
            "Up\to\tsub_7100032C40+20\tADD             X8, X8, #aNintendo@PAGEOFF",
            "Down\to\tsub_7100132F40\tADRP            X9, #aNintendo@PAGE",
            "Down\to\tsub_7100132F40+C\tADD             X9, X9, #aNintendo@PAGEOFF",
            "",
        ]);
        assert_eq!(
            path_references(&text).unwrap(),
            "&[path(8, 0x32C58, 8), path(9, 0x132F40, 12)]"
        );
        assert_eq!(path_references(HEADER).unwrap(), "&[]");
    }

    #[test]
    fn refuses_other_lists() {
        let adrp = "Up o sub_7100032C40+18 ADRP X8, #aNintendo@PAGE";
        let add = "Up o sub_7100032C40+20 ADD X8, X8, #aNintendo@PAGEOFF";
        for lines in [
            &[adrp][..],
            &[add, adrp],
            &[adrp, adrp],
            &[adrp, "Up o sub_7100042C40 ADD X8, X8, #aNintendo@PAGEOFF"],
            &[adrp, "Up o sub_70FFFFFFFF ADD X8, X8, #aNintendo@PAGEOFF"],
            &[adrp, "Up o sub_7100032C40+20 ADD"],
            &[adrp, "Up o sub_FFFFFFFFFFFFFFFF+FFFFFFFF ADD X8, X8"],
        ] {
            path_references(&list(lines)).unwrap_err();
        }
    }
}
