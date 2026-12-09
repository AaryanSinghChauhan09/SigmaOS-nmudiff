# SigmaOS-nmudiff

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

## See Also

- SigmaOS-uscan — debian/watch upstream scanner
- SigmaOS-dpkg-parsechangelog — changelog stanza parser
- SigmaOS-lintian — package policy checker
