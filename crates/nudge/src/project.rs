//! Which project a file belongs to, and which files a path covers.
//!
//! A project's root is the nearest folder holding `.git`, found by looking
//! at the filesystem, so nudge never runs git and works without it. Checks
//! run from the root, so tools find the project's own config.

use std::collections;
use std::path;

use ignore;

/// The root of the project holding `file`: the nearest ancestor with a
/// `.git` entry, or `fallback` when there is none.
#[must_use]
pub fn root(file: &path::Path, fallback: &path::Path) -> path::PathBuf {
  file
    .ancestors()
    .skip(1)
    .find(|dir| dir.join(".git").exists())
    .unwrap_or(fallback)
    .to_owned()
}

/// Groups `files` by project root, with paths made relative to it.
#[must_use]
pub fn group(
  files: &[path::PathBuf],
  fallback: &path::Path,
) -> collections::BTreeMap<path::PathBuf, Vec<path::PathBuf>> {
  let mut cache: collections::HashMap<path::PathBuf, path::PathBuf> =
    collections::HashMap::new();
  let mut groups: collections::BTreeMap<path::PathBuf, Vec<path::PathBuf>> =
    collections::BTreeMap::new();
  for file in files {
    let file = fallback.join(file);
    let dir = file.parent().unwrap_or(fallback);
    let root = if let Some(cached) = cache.get(dir) {
      cached.clone()
    } else {
      let found = root(&file, fallback);
      cache.insert(dir.to_owned(), found.clone());
      found
    };
    let relative = file.strip_prefix(&root).unwrap_or(&file).to_owned();
    groups.entry(root).or_default().push(relative);
  }
  groups
}

/// The files under `paths`. Directories are walked, skipping `.git` and
/// whatever `.gitignore` excludes, even outside a git repository. Hidden files
/// are kept, so `.github` workflows get checked too.
#[must_use]
pub fn walk(paths: &[path::PathBuf]) -> Vec<path::PathBuf> {
  let mut files = Vec::new();
  for path in paths {
    let walker = ignore::WalkBuilder::new(path)
      .hidden(false)
      // A project not yet under git still means its `.gitignore`: skip
      // `build/` and the like there too.
      .require_git(false)
      .filter_entry(|entry| entry.file_name() != ".git")
      .build();
    files.extend(
      walker
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
        .map(ignore::DirEntry::into_path),
    );
  }
  files
}
