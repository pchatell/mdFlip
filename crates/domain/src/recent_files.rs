//! The files the reader opened lately, newest first.

use std::path::{Path, PathBuf};

/// The most recently opened files, newest first, without duplicates and
/// at most [`RecentFiles::CAPACITY`] of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecentFiles {
    paths: Vec<PathBuf>,
}

impl RecentFiles {
    /// How many files the list keeps.
    pub const CAPACITY: usize = 10;

    /// An empty list.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A list read back from storage, newest first. Duplicates keep their
    /// first (newest) place, and anything beyond the capacity is dropped.
    #[must_use]
    pub fn from_newest_first(paths: impl IntoIterator<Item = PathBuf>) -> Self {
        let mut list = Self::new();
        for path in paths {
            if list.paths.len() == Self::CAPACITY {
                break;
            }
            if !list.contains(&path) {
                list.paths.push(path);
            }
        }
        list
    }

    /// Notes that `path` was just opened: it moves to the front, and the
    /// oldest file drops out when the list is full.
    pub fn record(&mut self, path: impl Into<PathBuf>) {
        let path = path.into();
        self.paths.retain(|known| *known != path);
        self.paths.insert(0, path);
        self.paths.truncate(Self::CAPACITY);
    }

    /// Forgets `path`. Returns whether it was in the list.
    pub fn remove(&mut self, path: &Path) -> bool {
        let before = self.paths.len();
        self.paths.retain(|known| known != path);
        self.paths.len() != before
    }

    /// Whether `path` is in the list.
    #[must_use]
    pub fn contains(&self, path: &Path) -> bool {
        self.paths.iter().any(|known| known == path)
    }

    /// The files, newest first.
    pub fn iter(&self) -> impl Iterator<Item = &Path> {
        self.paths.iter().map(PathBuf::as_path)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.paths.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &RecentFiles) -> Vec<String> {
        list.iter().map(|path| path.display().to_string()).collect()
    }

    #[test]
    fn starts_empty() {
        let list = RecentFiles::new();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn the_newest_file_comes_first() {
        let mut list = RecentFiles::new();
        list.record("a.md");
        list.record("b.md");
        assert_eq!(names(&list), ["b.md", "a.md"]);
    }

    #[test]
    fn reopening_a_file_moves_it_to_the_front_without_a_duplicate() {
        let mut list = RecentFiles::new();
        list.record("a.md");
        list.record("b.md");
        list.record("a.md");
        assert_eq!(names(&list), ["a.md", "b.md"]);
    }

    #[test]
    fn keeps_the_ten_most_recent_files() {
        let mut list = RecentFiles::new();
        for n in 1..=12 {
            list.record(format!("{n}.md"));
        }
        assert_eq!(list.len(), RecentFiles::CAPACITY);
        let expected: Vec<String> = (3..=12).rev().map(|n| format!("{n}.md")).collect();
        assert_eq!(names(&list), expected);
    }

    #[test]
    fn removes_a_file() {
        let mut list = RecentFiles::new();
        list.record("a.md");
        list.record("b.md");
        assert!(list.remove(Path::new("a.md")));
        assert_eq!(names(&list), ["b.md"]);
        assert!(!list.remove(Path::new("a.md")));
        assert!(!list.contains(Path::new("a.md")));
        assert!(list.contains(Path::new("b.md")));
    }

    #[test]
    fn a_stored_list_is_cleaned_of_duplicates_and_extra_files() {
        let stored = ["b.md", "a.md", "b.md", "c.md"].map(PathBuf::from);
        assert_eq!(
            names(&RecentFiles::from_newest_first(stored)),
            ["b.md", "a.md", "c.md"]
        );

        let many = (1..=15).map(|n| PathBuf::from(format!("{n}.md")));
        let list = RecentFiles::from_newest_first(many);
        assert_eq!(list.len(), RecentFiles::CAPACITY);
        assert_eq!(names(&list)[0], "1.md");
        assert_eq!(names(&list)[9], "10.md");
    }
}
