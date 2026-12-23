//! The file a launch of MdFlip opens: by the command line, a double-click
//! or "Open with" (ADR 0014).

use crate::document::is_markdown;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The file a launch opens: the first argument with a Markdown extension
/// (`md` or `markdown`, in any case), the others ignored. A relative path
/// is resolved against `cwd`, the working directory of the launch. `None`
/// when no argument names a Markdown file.
///
/// `args` are the arguments after the program name.
pub fn launch_file<I>(args: I, cwd: &Path) -> Option<PathBuf>
where
    I: IntoIterator,
    I::Item: Into<OsString>,
{
    args.into_iter()
        .map(|arg| PathBuf::from(arg.into()))
        .find(|path| is_markdown(path))
        .map(|path| cwd.join(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cwd() -> PathBuf {
        PathBuf::from("/home/reader/docs")
    }

    #[test]
    fn a_relative_path_is_resolved_against_the_working_directory() {
        assert_eq!(launch_file(["notes.md"], &cwd()), Some(cwd().join("notes.md")));
        assert_eq!(
            launch_file(["sub/../notes.md"], &cwd()),
            Some(cwd().join("sub/../notes.md"))
        );
    }

    #[test]
    fn an_absolute_path_is_kept() {
        let path = std::env::temp_dir().join("notes.md");
        assert_eq!(launch_file([path.clone()], &cwd()), Some(path));
    }

    #[test]
    fn only_the_first_markdown_path_is_opened() {
        assert_eq!(
            launch_file(["--automation", "image.png", "a.markdown", "b.md"], &cwd()),
            Some(cwd().join("a.markdown"))
        );
    }

    #[test]
    fn no_markdown_path_opens_nothing() {
        assert_eq!(launch_file(Vec::<OsString>::new(), &cwd()), None);
        assert_eq!(
            launch_file(["notes.txt", "md", ".md", "a.mdx", "--flag"], &cwd()),
            None
        );
    }

    #[test]
    fn the_extension_is_compared_without_case() {
        assert_eq!(launch_file(["README.MD"], &cwd()), Some(cwd().join("README.MD")));
        assert_eq!(
            launch_file(["notes.Markdown"], &cwd()),
            Some(cwd().join("notes.Markdown"))
        );
    }
}
