# SigmaOS-nmudiff

nmudiff-compatible Debian metadata differ: deb822/.dsc/.changes parser with multiline Files/Checksums fields, field-level diff (added/removed/changed), file-list row comparison

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `nmudiff`, `sigmaos-nmudiff`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 8 unit tests green; clippy -D warnings clean; fmt clean; tests/build-deb.sh PASS`
- **Next milestone:** changelog-entry comparison; remote .dsc fetching; --json output

## Overview

Category: packaging
Kind: library
Language: Rust

`nmudiff`-compatible metadata differ (devscripts). Parses deb822-style
control files — `.dsc`, `.changes`, `debian/control` — including
multiline `Files:`/`Checksums-*` continuation fields, and diffs two
versions field by field:

- scalar fields → `Added` / `Removed` / `Changed` with old/new values
- file-list fields → added/removed filenames and changed
  checksum/size rows

## Usage

```sh
nmudiff old.dsc new.dsc
```

## Library

`parse_deb822`, `parse_file_list`, `diff_control`, `render_diff`,
`FieldDiff`, `DiffKind`.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-nmudiff_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS Debian
overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-nmudiff` — never the upstream archive name — so
it cannot collide with the corresponding Debian package.
`tests/build-deb.sh` verifies the package. Flags: `--debug`,
`--output=DIR`, `--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## What's next

- Declared next milestone: changelog-entry comparison; remote .dsc fetching; --json output
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-uscan — debian/watch upstream scanner
- SigmaOS-dpkg-parsechangelog — changelog stanza parser
- SigmaOS-lintian — package policy checker

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-nmudiff)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
