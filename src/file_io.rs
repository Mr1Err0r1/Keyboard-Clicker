use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub const MAX_WORKFLOW_FILE_BYTES: u64 = 2 * 1024 * 1024;
pub const MAX_SETTINGS_FILE_BYTES: u64 = 4 * 1024 * 1024;
const TEMP_FILE_ATTEMPTS: usize = 16;
static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Read a UTF-8 text file while enforcing the limit on bytes actually read.
///
/// Reading at most `max_bytes + 1` avoids relying on file metadata, which may
/// become stale between a size check and the read.
pub fn read_utf8_limited(path: &Path, max_bytes: u64) -> io::Result<String> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("File exceeds the maximum supported size of {max_bytes} bytes."),
        ));
    }
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Replace `path` only after the complete contents have been written to a
/// sibling temporary file. A failed write or rename leaves the old destination
/// untouched.
pub fn atomic_write(path: &Path, contents: &[u8]) -> io::Result<()> {
    let (temporary_path, mut temporary_file) = create_temporary_sibling(path)?;
    let write_result = temporary_file
        .write_all(contents)
        .and_then(|()| temporary_file.sync_all());
    drop(temporary_file);

    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temporary_path, path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }
    Ok(())
}

fn create_temporary_sibling(path: &Path) -> io::Result<(PathBuf, File)> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file_name = path.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "The destination path must include a file name.",
        )
    })?;

    for _ in 0..TEMP_FILE_ATTEMPTS {
        let sequence = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut temporary_name = OsString::from(".");
        temporary_name.push(file_name);
        temporary_name.push(format!(".{}.{}.tmp", std::process::id(), sequence));
        let temporary_path = parent.join(temporary_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)
        {
            Ok(file) => return Ok((temporary_path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Could not create a unique temporary file for the export.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_directory(label: &str) -> PathBuf {
        let sequence = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "keyboard-clicker-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn bounded_read_accepts_limit_and_rejects_limit_plus_one() {
        let directory = temporary_directory("bounded-read");
        let path = directory.join("input.json");
        fs::write(&path, b"12345").unwrap();
        assert_eq!(read_utf8_limited(&path, 5).unwrap(), "12345");

        fs::write(&path, b"123456").unwrap();
        assert_eq!(
            read_utf8_limited(&path, 5).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn bounded_read_rejects_invalid_utf8() {
        let directory = temporary_directory("invalid-utf8");
        let path = directory.join("input.json");
        fs::write(&path, [0xff, 0xfe]).unwrap();
        assert_eq!(
            read_utf8_limited(&path, 2).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn atomic_write_replaces_a_file_only_after_success() {
        let directory = temporary_directory("atomic-replace");
        let path = directory.join("output.json");
        fs::write(&path, b"old contents").unwrap();
        atomic_write(&path, b"new contents").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new contents");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn atomic_write_failure_preserves_existing_destination_directory() {
        let directory = temporary_directory("atomic-failure");
        let destination = directory.join("output.json");
        fs::create_dir(&destination).unwrap();
        let sentinel = destination.join("keep.txt");
        fs::write(&sentinel, b"preserve me").unwrap();

        assert!(atomic_write(&destination, b"replacement").is_err());
        assert_eq!(fs::read(&sentinel).unwrap(), b"preserve me");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }
}
