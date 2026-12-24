#!/bin/sh
# Builds emummc.kipm for hekate, and emummc.kip and emummc_unpacked.kip for Atmosphere.
set -e
cd "$(dirname "$0")"
cargo build-switch --release
cargo pack "${CARGO_TARGET_DIR:-target}/aarch64-nintendo-switch-freestanding/release/emummc" program/emummc.json .
