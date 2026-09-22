#!/usr/bin/env just --justfile

#
# Development helper targets. Optional.
#
default:
    @just --list

alias b := build
alias r := run

# For 'esp-idf-sys' builds, 'nightly' is a must. 'rust-toolchain.toml' adds it to us, and may enforce a specific version.
# This is only for commentary purposes.
nightly := ""

build:
	cargo {{nightly}} build --release -vv \
		--jobs 1

run:
	cargo {{nightly}} run --release -vv
