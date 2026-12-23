//! Session-start check: a Read, Edit, or Grep path pattern that matches no existing path.

use std::path::{Path, PathBuf};

use crate::types::{PermissionRule, ToolFilter};

use super::path_glob_matches;
use super::path_match::{RuleBase, path_match_forms};

/// Stop before a full-filesystem walk. Hitting the cap has not proved a miss, so the rule is left alone.
const MATCH_WALK_CAP: usize = 20_000;

pub fn unmatched_path_rule_warnings(cwd: &Path, rules: &[PermissionRule]) -> Vec<String> {
    rules
        .iter()
        .filter(|rule| {
            matches!(
                rule.tool,
                ToolFilter::Read | ToolFilter::Edit | ToolFilter::Grep
            )
        })
        .filter_map(|rule| {
            let pattern = rule.pattern.as_deref()?.trim();
            if pattern.is_empty() || is_unscoped_path_pattern(pattern) {
                return None;
            }
            if path_pattern_matches_existing(pattern, cwd) {
                None
            } else {
                Some(warning_line(rule, pattern))
            }
        })
        .collect()
}

fn warning_line(rule: &PermissionRule, pattern: &str) -> String {
    let shown = rule.written.clone().unwrap_or_else(|| {
        let tool = match rule.tool {
            ToolFilter::Read => "Read",
            ToolFilter::Edit => "Edit",
            ToolFilter::Grep => "Grep",
            _ => "Read",
        };
        format!("{tool}({pattern})")
    });
    format!("grok: permission rule matches no path: {shown}")
}

fn is_unscoped_path_pattern(pattern: &str) -> bool {
    let Ok(pat) = glob::Pattern::new(pattern) else {
        return false;
    };
    [
        "a",
        "src/main.rs",
        "./src/main.rs",
        "/tmp/proj/src/main.rs",
        "dir/sub/file.txt",
        ".hidden",
    ]
    .iter()
    .all(|text| path_glob_matches(text, &pat))
}

fn path_pattern_matches_existing(pattern: &str, cwd: &Path) -> bool {
    let Ok(pat) = glob::Pattern::new(pattern) else {
        return false;
    };
    if !has_glob_meta(pattern) {
        return literal_path_exists(pattern, cwd);
    }
    let Some(root) = search_root(pattern, cwd) else {
        return false;
    };
    walk_finds_match(&root, cwd, &pat)
}

fn has_glob_meta(pattern: &str) -> bool {
    pattern.chars().any(|ch| matches!(ch, '*' | '?' | '['))
}

fn literal_path_exists(pattern: &str, cwd: &Path) -> bool {
    let path = Path::new(pattern);
    let candidate = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    std::fs::symlink_metadata(&candidate).is_ok()
}

fn literal_prefix(pattern: &str) -> &str {
    let mut end = 0;
    for (index, ch) in pattern.char_indices() {
        if matches!(ch, '*' | '?' | '[') {
            break;
        }
        end = index + ch.len_utf8();
    }
    pattern.get(..end).unwrap_or("")
}

fn search_root(pattern: &str, cwd: &Path) -> Option<PathBuf> {
    let prefix = literal_prefix(pattern);
    let prefix_path = Path::new(prefix);
    let anchored = if prefix.is_empty() {
        cwd.to_path_buf()
    } else if prefix_path.is_absolute() {
        prefix_path.to_path_buf()
    } else {
        cwd.join(prefix_path)
    };
    let dir = if prefix.ends_with('/') || prefix.ends_with('\\') {
        anchored
    } else {
        anchored
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or(anchored)
    };
    dir.is_dir().then_some(dir)
}

fn walk_finds_match(root: &Path, cwd: &Path, pat: &glob::Pattern) -> bool {
    let mut remaining = MATCH_WALK_CAP;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if remaining == 0 {
            return true;
        }
        if path_matches_pattern(&dir, cwd, pat) {
            return true;
        }
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries {
            if remaining == 0 {
                return true;
            }
            remaining -= 1;
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            if path_matches_pattern(&path, cwd, pat) {
                return true;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() && !file_type.is_symlink() {
                stack.push(path);
            }
        }
    }
    false
}

fn path_matches_pattern(path: &Path, cwd: &Path, pat: &glob::Pattern) -> bool {
    let text = path.to_string_lossy();
    let base = RuleBase::new(cwd);
    path_match_forms(&text, Some(&base))
        .iter()
        .any(|form| path_glob_matches(form, pat))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::parse_permission_rule;
    use crate::types::RuleAction;

    fn rule(text: &str) -> PermissionRule {
        parse_permission_rule(text, RuleAction::Allow).unwrap()
    }

    #[test]
    fn a_missing_read_edit_or_grep_pattern_warns() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("kept.rs"), "fn kept() {}\n").unwrap();
        let lines = unmatched_path_rule_warnings(
            dir.path(),
            &[
                rule("Read(missing/**/*.rs)"),
                rule("Edit(no-such-file.rs)"),
                rule("Grep(absent/*.log)"),
                rule("Read(kept.rs)"),
                rule("Read(*)"),
                rule("Bash(missing)"),
            ],
        );
        assert_eq!(
            lines,
            vec![
                "grok: permission rule matches no path: Read(missing/**/*.rs)".to_string(),
                "grok: permission rule matches no path: Edit(no-such-file.rs)".to_string(),
                "grok: permission rule matches no path: Grep(absent/*.log)".to_string(),
            ]
        );
    }

    #[test]
    fn a_pattern_that_matches_a_nested_file_does_not_warn() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "fn lib() {}\n").unwrap();
        let lines = unmatched_path_rule_warnings(dir.path(), &[rule("Edit(src/**/*.rs)")]);
        assert!(lines.is_empty(), "{lines:?}");
    }
}
