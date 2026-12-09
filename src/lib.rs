// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! nmudiff-compatible Debian package metadata differ.
//!
//! devscripts' `nmudiff` compares the metadata of two versions of a
//! package — normally `.dsc`/`.changes` files — field by field and
//! reports what changed (new fields, removed fields, changed values,
//! file-list/checksum differences). This module parses deb822 control
//! files (including multiline `Files:`/`Checksums-*` fields) and produces
//! a structured diff.

use std::collections::BTreeMap;

/// A parsed deb822-style control file: ordered fields with continuation
/// lines folded into the value (newlines preserved).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Control {
    /// Fields in file order; duplicate keys allowed (e.g. multiple
    /// `Files:`-style entries are rare but legal).
    pub fields: Vec<(String, String)>,
}

impl Control {
    /// First value for `key` (case-insensitive), if present.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// All values for `key`.
    pub fn get_all(&self, key: &str) -> Vec<&str> {
        self.fields
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
            .collect()
    }
}

/// Parse deb822 text into a `Control`. Continuation lines (leading
/// whitespace) append to the previous field's value with `\n`.
pub fn parse_deb822(text: &str) -> Control {
    let mut c = Control::default();
    for raw in text.lines() {
        if raw.trim().is_empty() {
            // Blank line ends a stanza; nmudiff inputs are single-stanza,
            // so just stop appending.
            continue;
        }
        if raw.starts_with(' ') || raw.starts_with('\t') {
            if let Some((_, v)) = c.fields.last_mut() {
                // deb822: strip exactly one leading whitespace char.
                let cont = raw
                    .strip_prefix(|ch| ch == ' ' || ch == '\t')
                    .unwrap_or(raw);
                if !v.is_empty() {
                    v.push('\n');
                }
                v.push_str(cont);
            }
            continue;
        }
        if let Some((k, v)) = raw.split_once(':') {
            let k = k.trim();
            if !k.is_empty() {
                c.fields.push((k.to_string(), v.trim().to_string()));
            }
        }
        // Non `Key:` lines are ignored (comments, malformed).
    }
    c
}

/// Parse a `Files:`/`Checksums-*` multiline field into rows.
///
/// Format per debian-policy: `<checksum> <size> <filename>` per line.
pub fn parse_file_list(value: &str) -> Vec<FileEntry> {
    value
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let checksum = it.next()?;
            let size = it.next()?.parse::<u64>().ok()?;
            let filename = it.next()?.to_string();
            Some(FileEntry {
                checksum: checksum.to_string(),
                size,
                filename,
            })
        })
        .collect()
}

/// One row of a `Files:`/`Checksums-*` field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// Checksum/hash value.
    pub checksum: String,
    /// Size in bytes.
    pub size: u64,
    /// Archive member filename.
    pub filename: String,
}

/// Kind of difference for one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    /// Field present only in the new version.
    Added,
    /// Field present only in the old version.
    Removed,
    /// Field present in both with different values.
    Changed,
}

/// One field-level difference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDiff {
    /// Field name (canonical case from the new file when added/changed).
    pub field: String,
    /// Difference kind.
    pub kind: DiffKind,
    /// Old value (`None` when added).
    pub old: Option<String>,
    /// New value (`None` when removed).
    pub new: Option<String>,
}

/// Fields nmudiff treats as file lists (multiline, order-insensitive for
/// comparison purposes we still compare as sets of filenames).
const FILE_LIST_FIELDS: &[&str] = &[
    "Files",
    "Checksums-Sha1",
    "Checksums-Sha256",
    "Checksums-Md5",
];

/// Diff two parsed control files field-by-field.
///
/// Comparison is by field name (case-insensitive). Multiline file-list
/// fields are compared as sorted filename sets plus checksum/size rows —
/// a changed checksum for the same filename reports as `Changed` with the
/// differing rows summarized.
pub fn diff_control(old: &Control, new: &Control) -> Vec<FieldDiff> {
    let mut diffs = Vec::new();
    let mut seen: Vec<String> = Vec::new();

    for (k, v) in &new.fields {
        let key_l = k.to_lowercase();
        if seen.iter().any(|s| s == &key_l) {
            continue; // duplicate field names compared once
        }
        seen.push(key_l.clone());
        let old_vals = old.get_all(k);
        let is_file_list = FILE_LIST_FIELDS.iter().any(|f| f.eq_ignore_ascii_case(k));
        if is_file_list {
            diff_file_list(&mut diffs, k, &old_vals, v);
            continue;
        }
        match old.get(k) {
            None => diffs.push(FieldDiff {
                field: k.clone(),
                kind: DiffKind::Added,
                old: None,
                new: Some(v.clone()),
            }),
            Some(ov) if ov != v => diffs.push(FieldDiff {
                field: k.clone(),
                kind: DiffKind::Changed,
                old: Some(ov.to_string()),
                new: Some(v.clone()),
            }),
            _ => {}
        }
    }

    // Fields only in old.
    for (k, v) in &old.fields {
        let key_l = k.to_lowercase();
        if seen.iter().any(|s| s == &key_l) {
            continue;
        }
        if new.get(k).is_none() {
            diffs.push(FieldDiff {
                field: k.clone(),
                kind: DiffKind::Removed,
                old: Some(v.clone()),
                new: None,
            });
        }
    }
    diffs
}

/// Compare a file-list field: report added/removed filenames and changed
/// checksums/sizes.
fn diff_file_list(diffs: &mut Vec<FieldDiff>, field: &str, old_vals: &[&str], new_val: &str) {
    let old_entries: Vec<FileEntry> = old_vals.iter().flat_map(|v| parse_file_list(v)).collect();
    let new_entries = parse_file_list(new_val);
    let old_map: BTreeMap<&str, &FileEntry> = old_entries
        .iter()
        .map(|e| (e.filename.as_str(), e))
        .collect();
    let new_map: BTreeMap<&str, &FileEntry> = new_entries
        .iter()
        .map(|e| (e.filename.as_str(), e))
        .collect();

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    for (name, ne) in &new_map {
        match old_map.get(name) {
            None => added.push((*name).to_string()),
            Some(oe) if **oe != **ne => changed.push((*name).to_string()),
            _ => {}
        }
    }
    for name in old_map.keys() {
        if !new_map.contains_key(name) {
            removed.push((*name).to_string());
        }
    }

    if added.is_empty() && removed.is_empty() && changed.is_empty() {
        return;
    }
    let mut summary = String::new();
    if !added.is_empty() {
        summary.push_str(&format!("+{} files: {}", added.len(), added.join(", ")));
    }
    if !removed.is_empty() {
        if !summary.is_empty() {
            summary.push_str("; ");
        }
        summary.push_str(&format!("-{} files: {}", removed.len(), removed.join(", ")));
    }
    if !changed.is_empty() {
        if !summary.is_empty() {
            summary.push_str("; ");
        }
        summary.push_str(&format!(
            "~{} changed: {}",
            changed.len(),
            changed.join(", ")
        ));
    }
    let kind = if old_vals.is_empty() {
        DiffKind::Added
    } else {
        DiffKind::Changed
    };
    diffs.push(FieldDiff {
        field: field.to_string(),
        kind,
        old: if old_vals.is_empty() {
            None
        } else {
            Some(format!("{} file(s)", old_entries.len()))
        },
        new: Some(summary),
    });
}

/// Human-readable rendering of a diff, nmudiff-style.
pub fn render_diff(old_name: &str, new_name: &str, diffs: &[FieldDiff]) -> String {
    let mut s = format!("nmudiff: {old_name} -> {new_name}\n");
    if diffs.is_empty() {
        s.push_str("no metadata differences\n");
        return s;
    }
    for d in diffs {
        let tag = match d.kind {
            DiffKind::Added => "+",
            DiffKind::Removed => "-",
            DiffKind::Changed => "~",
        };
        s.push_str(&format!("{tag} {}\n", d.field));
        if let (Some(o), Some(n)) = (&d.old, &d.new) {
            // Show a compact value preview for scalar fields.
            if !o.contains('\n') && !n.contains('\n') && o.len() + n.len() < 200 {
                s.push_str(&format!("    - {o}\n    + {n}\n"));
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const DSC_OLD: &str = "\
Format: 3.0 (quilt)
Source: foo
Binary: foo foo-common
Version: 1.2-1
Maintainer: A U Thor <a@example.com>
Uploaders: B <b@example.com>
Changed-By: C <c@example.com>
Files:
 abc123 100 foo_1.2.orig.tar.gz
 def456 200 foo_1.2-1.debian.tar.xz
 789abc 50 foo_1.2-1.dsc
Checksums-Sha256:
 aaaa 100 foo_1.2.orig.tar.gz
 bbbb 200 foo_1.2-1.debian.tar.xz
";

    const DSC_NEW: &str = "\
Format: 3.0 (quilt)
Source: foo
Binary: foo foo-common foo-doc
Version: 1.3-1
Maintainer: A U Thor <a@example.com>
Uploaders: B <b@example.com>
Changed-By: D <d@example.com>
Files:
 abc123 100 foo_1.3.orig.tar.gz
 def456 200 foo_1.3-1.debian.tar.xz
 789abc 50 foo_1.3-1.dsc
 ccc999 10 foo_1.3-1_amd64.buildinfo
Checksums-Sha256:
 aaaa 100 foo_1.3.orig.tar.gz
 bbbb 200 foo_1.3-1.debian.tar.xz
 dddd 10 foo_1.3-1_amd64.buildinfo
";

    #[test]
    fn parse_control_fields_and_continuation() {
        let c = parse_deb822(DSC_OLD);
        assert_eq!(c.get("Source"), Some("foo"));
        assert_eq!(c.get("Version"), Some("1.2-1"));
        let files = c.get("Files").unwrap();
        assert!(files.contains('\n'));
        assert_eq!(files.lines().count(), 3);
    }

    #[test]
    fn parse_file_list_rows() {
        let entries = parse_file_list("abc 100 a.deb\ndef 200 b.deb\n");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].filename, "a.deb");
        assert_eq!(entries[1].size, 200);
    }

    #[test]
    fn diff_reports_scalar_changes() {
        let old = parse_deb822(DSC_OLD);
        let new = parse_deb822(DSC_NEW);
        let diffs = diff_control(&old, &new);
        let by_field: std::collections::BTreeMap<_, _> =
            diffs.iter().map(|d| (d.field.as_str(), d)).collect();
        assert_eq!(by_field["Version"].kind, DiffKind::Changed);
        assert_eq!(by_field["Changed-By"].kind, DiffKind::Changed);
        assert_eq!(by_field["Binary"].kind, DiffKind::Changed);
        // Files/Checksums-Sha256 are file-list fields
        assert!(by_field.contains_key("Files"));
        assert!(by_field.contains_key("Checksums-Sha256"));
    }

    #[test]
    fn diff_added_removed_fields() {
        let old = parse_deb822("A: 1\nB: 2\n");
        let new = parse_deb822("A: 1\nC: 3\n");
        let diffs = diff_control(&old, &new);
        assert!(diffs
            .iter()
            .any(|d| d.field == "B" && d.kind == DiffKind::Removed));
        assert!(diffs
            .iter()
            .any(|d| d.field == "C" && d.kind == DiffKind::Added));
        assert!(!diffs.iter().any(|d| d.field == "A"));
    }

    #[test]
    fn identical_controls_no_diff() {
        let a = parse_deb822(DSC_OLD);
        let b = parse_deb822(DSC_OLD);
        assert!(diff_control(&a, &b).is_empty());
    }

    #[test]
    fn file_list_detects_added_removed_changed() {
        let old = parse_deb822("Files:\n h1 10 a.deb\n h2 20 b.deb\n h3 30 c.deb\n");
        let new = parse_deb822("Files:\n h1 10 a.deb\n h2X 21 b.deb\n h4 40 d.deb\n");
        let diffs = diff_control(&old, &new);
        assert_eq!(diffs.len(), 1);
        let d = &diffs[0];
        assert_eq!(d.field, "Files");
        assert_eq!(d.kind, DiffKind::Changed);
        let n = d.new.as_deref().unwrap();
        assert!(n.contains("+1 files: d.deb"));
        assert!(n.contains("-1 files: c.deb"));
        assert!(n.contains("~1 changed: b.deb"));
    }

    #[test]
    fn render_shows_tags() {
        let old = parse_deb822("V: 1\n");
        let new = parse_deb822("V: 2\nX: y\n");
        let diffs = diff_control(&old, &new);
        let out = render_diff("old.dsc", "new.dsc", &diffs);
        assert!(out.contains("~ V"));
        assert!(out.contains("+ X"));
        assert!(out.contains("old.dsc -> new.dsc"));
    }

    #[test]
    fn get_all_duplicate_fields() {
        let c = parse_deb822("X: 1\nX: 2\n");
        assert_eq!(c.get_all("X"), vec!["1", "2"]);
    }

    #[test]
    fn empty_and_malformed_input() {
        let c = parse_deb822("garbage line\n\n: bad\n");
        assert!(c.fields.is_empty());
    }
}
