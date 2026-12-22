//! [`ImageStore`] over `std::fs`.

use mdflip_application::{ImageError, ImageStore};
use std::fs::File;
use std::io::{self, Read as _};
use std::path::Path;

/// Reads image files from the local file system.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdImageStore;

impl ImageStore for StdImageStore {
    fn read(&self, path: &Path, max_bytes: u64) -> Result<Vec<u8>, ImageError> {
        let file = File::open(path).map_err(|error| image_error(error.kind()))?;
        let metadata = file.metadata().map_err(|error| image_error(error.kind()))?;
        if !metadata.is_file() {
            return Err(ImageError::CannotRead);
        }
        if metadata.len() > max_bytes {
            return Err(ImageError::TooLarge);
        }
        // The file may grow between the check and the read: never read more
        // than one byte past the limit.
        let mut bytes = Vec::new();
        file.take(max_bytes.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|error| image_error(error.kind()))?;
        if bytes.len() as u64 > max_bytes {
            return Err(ImageError::TooLarge);
        }
        Ok(bytes)
    }
}

/// A missing file is `NotFound`; any other I/O failure (permissions, a
/// device error) means the file cannot be read.
fn image_error(kind: io::ErrorKind) -> ImageError {
    match kind {
        io::ErrorKind::NotFound => ImageError::NotFound,
        _ => ImageError::CannotRead,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn reads_an_image_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("logo.png");
        fs::write(&path, [0x89, b'P', b'N', b'G']).unwrap();
        assert_eq!(StdImageStore.read(&path, 4).unwrap(), [0x89, b'P', b'N', b'G']);
    }

    #[test]
    fn a_missing_file_is_not_found() {
        let dir = TempDir::new().unwrap();
        assert_eq!(
            StdImageStore.read(&dir.path().join("missing.png"), 10),
            Err(ImageError::NotFound)
        );
    }

    #[test]
    fn a_folder_cannot_be_read() {
        let dir = TempDir::new().unwrap();
        assert_eq!(StdImageStore.read(dir.path(), 10), Err(ImageError::CannotRead));
    }

    #[test]
    fn a_file_over_the_limit_is_too_large() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("big.png");
        fs::write(&path, [0; 5]).unwrap();
        assert_eq!(StdImageStore.read(&path, 4), Err(ImageError::TooLarge));
        assert_eq!(StdImageStore.read(&path, 5).unwrap().len(), 5);
    }
}
