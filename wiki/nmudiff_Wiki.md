# SigmaOS-nmudiff Component Wiki

nmudiff-compatible Debian metadata differ: deb822/.dsc/.changes parser with multiline Files/Checksums fields, field-level diff (added/removed/changed), file-list row comparison

## Overview

SigmaOS-nmudiff is a SigmaOS component. **Kind:** library · **Category:** packaging

**Provides:** `nmudiff`, `sigmaos-nmudiff`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 8 unit tests green; clippy -D warnings clean; fmt clean; tests/build-deb.sh PASS

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** changelog-entry comparison; remote .dsc fetching; --json output

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
