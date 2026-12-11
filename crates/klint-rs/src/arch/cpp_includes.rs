use std::path::{Path, PathBuf};

use crate::files::normalize_path;

/// Where `#include` looks, in the compiler's order. A quoted include tries the
/// including file's own directory first, then the include directories; a
/// `<system>` include tries only the include directories. The first directory
/// that holds the header wins. A header found nowhere is left unresolved, since
/// it lives on a path klint was not told about.
pub(super) struct IncludeDirs(Vec<PathBuf>);

impl IncludeDirs {
    pub(super) fn new(root: &Path, dirs: &[String]) -> Self {
        Self(
            dirs.iter()
                .map(|dir| normalize_path(&root.join(dir)))
                .collect(),
        )
    }

    pub(super) fn resolve(&self, file: &Path, specifier: &str) -> Option<PathBuf> {
        let (path, own_dir) = match specifier.strip_prefix('<') {
            Some(system) => (system.trim_end_matches('>'), None),
            None => (specifier, file.parent()),
        };

        own_dir
            .into_iter()
            .chain(self.0.iter().map(PathBuf::as_path))
            .map(|dir| normalize_path(&dir.join(path)))
            .find(|header| header.is_file())
    }
}
