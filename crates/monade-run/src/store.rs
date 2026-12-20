//! Reading and writing the two foundation files, with their guards.
//!
//! - A missing file means the start: empty point 0, genesis specifications.
//! - A file must be in canonical form: a hand edit is refused.
//! - A new text must begin with the old one: rows are only ever added.

use monade_core::origin::{Origin, OriginError};
use monade_core::specs::{SpecError, Specs};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// File name of point 0 inside the foundations folder.
pub const ORIGIN_FILE: &str = "origin.txt";
/// File name of the specifications inside the foundations folder.
pub const SPECS_FILE: &str = "specs.txt";

/// Everything that can go wrong with the files.
#[derive(Debug)]
pub enum StoreError {
    /// The file cannot be read or written.
    Io(PathBuf, io::Error),
    /// Point 0 cannot be read or the change is refused.
    Origin(OriginError),
    /// The specifications cannot be read or the change is refused.
    Specs(SpecError),
    /// The file is not in canonical form (edited by hand?).
    NotCanonical(PathBuf),
    /// The new text does not begin with the old one.
    NotAppendOnly(PathBuf),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(p, e) => write!(f, "{}: {e}", p.display()),
            StoreError::Origin(e) => write!(f, "point 0: {e}"),
            StoreError::Specs(e) => write!(f, "specifications: {e}"),
            StoreError::NotCanonical(p) => {
                write!(
                    f,
                    "{}: not in canonical form (edited by hand?)",
                    p.display()
                )
            }
            StoreError::NotAppendOnly(p) => {
                write!(f, "{}: refused, existing rows would change", p.display())
            }
        }
    }
}

impl From<OriginError> for StoreError {
    fn from(e: OriginError) -> Self {
        StoreError::Origin(e)
    }
}

impl From<SpecError> for StoreError {
    fn from(e: SpecError) -> Self {
        StoreError::Specs(e)
    }
}

/// The text of a file, `None` if it does not exist; CRLF read as LF.
fn read_text(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(Some(t.replace("\r\n", "\n"))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(StoreError::Io(path.to_path_buf(), e)),
    }
}

/// Reads a log with `parse`, or `start` if the file is missing; checks canonical form.
fn load<T, E>(
    path: &Path,
    start: T,
    parse: impl Fn(&str) -> Result<T, E>,
    print: impl Fn(&T) -> String,
) -> Result<T, StoreError>
where
    StoreError: From<E>,
{
    let Some(text) = read_text(path)? else {
        return Ok(start);
    };
    let value = parse(&text)?;
    if print(&value) != text {
        return Err(StoreError::NotCanonical(path.to_path_buf()));
    }
    Ok(value)
}

/// File name of the lock shared by every writer of the foundations folder. It stays at a stable
/// path: closing the descriptor releases the operating-system lock, even after a crash.
pub const LOCK_FILE: &str = ".foundations.lock";

/// Takes the exclusive lock of the foundations folder (blocking).
fn lock(dir: &Path) -> Result<fs::File, StoreError> {
    let io = |e| StoreError::Io(dir.to_path_buf(), e);
    fs::create_dir_all(dir).map_err(io)?;
    let path = dir.join(LOCK_FILE);
    let file = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|e| StoreError::Io(path.clone(), e))?;
    file.lock().map_err(|e| StoreError::Io(path, e))?;
    Ok(file)
}

/// Writes `new`, only if it begins with the current text of the file. The caller holds the
/// lock: the text compared is the text replaced. The temporary file is unique to this process,
/// synchronised before the rename, and keeps the permissions of the file it replaces.
fn save(path: &Path, new: &str) -> Result<(), StoreError> {
    let old = read_text(path)?;
    if let Some(old) = old {
        if !new.starts_with(&old) {
            return Err(StoreError::NotAppendOnly(path.to_path_buf()));
        }
    }
    let io = |e| StoreError::Io(path.to_path_buf(), e);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io)?;
    }
    let tmp = path.with_extension(format!("txt.{}.tmp", std::process::id()));
    let write = || -> io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        io::Write::write_all(&mut f, new.as_bytes())?;
        if let Ok(meta) = fs::metadata(path) {
            f.set_permissions(meta.permissions())?;
        }
        f.sync_all()
    };
    if let Err(e) = write().and_then(|()| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(io(e));
    }
    Ok(())
}

/// Reads, changes and writes one log under the lock of `dir`: two writers never interleave,
/// so a change that returned success is never lost.
fn update<T, R, E>(
    dir: &Path,
    file: &str,
    read: impl Fn(&Path) -> Result<T, StoreError>,
    print: impl Fn(&T) -> String,
    change: impl FnOnce(&mut T) -> Result<R, E>,
) -> Result<R, E>
where
    E: From<StoreError>,
{
    let _guard = lock(dir)?;
    let mut value = read(dir)?;
    let out = change(&mut value)?;
    save(&dir.join(file), &print(&value))?;
    Ok(out)
}

/// Changes point 0 in `dir` under the lock and saves it; nothing is written on error.
pub fn update_origin<R, E: From<StoreError>>(
    dir: &Path,
    change: impl FnOnce(&mut Origin) -> Result<R, E>,
) -> Result<R, E> {
    update(dir, ORIGIN_FILE, load_origin, Origin::to_text, change)
}

/// Changes the specifications in `dir` under the lock and saves them; nothing is written on
/// error.
pub fn update_specs<R, E: From<StoreError>>(
    dir: &Path,
    change: impl FnOnce(&mut Specs) -> Result<R, E>,
) -> Result<R, E> {
    update(dir, SPECS_FILE, load_specs, Specs::to_text, change)
}

/// Reads point 0 from `dir`.
pub fn load_origin(dir: &Path) -> Result<Origin, StoreError> {
    load(
        &dir.join(ORIGIN_FILE),
        Origin::new(),
        Origin::from_text,
        Origin::to_text,
    )
}

/// Reads and checks the specifications from `dir`.
pub fn load_specs(dir: &Path) -> Result<Specs, StoreError> {
    load(
        &dir.join(SPECS_FILE),
        Specs::genesis(),
        Specs::from_text,
        Specs::to_text,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Code review 2026-12-20 (C3.1): with 12 concurrent writers 9 of 24 confirmed keys were
    /// lost (read, then rename, outside any lock; one shared temporary name). Every change that
    /// returned success must be read back, exactly once.
    #[test]
    fn concurrent_writers_lose_no_confirmed_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_path_buf();
        let threads: Vec<_> = (0..12)
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    (0..4)
                        .map(|i| {
                            let key = format!("prova.k{t}x{i}");
                            store_set(&path, &key).map(|()| key)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut confirmed = Vec::new();
        for t in threads {
            for r in t.join().unwrap() {
                confirmed.push(r.expect("a locked writer must never be refused"));
            }
        }
        let specs = load_specs(&path).unwrap();
        assert_eq!(confirmed.len(), 48);
        for key in &confirmed {
            assert_eq!(
                specs.history().iter().filter(|s| &s.key == key).count(),
                1,
                "{key}"
            );
        }
        // No temporary file is left behind.
        let left: Vec<_> = fs::read_dir(&path)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(left.is_empty());
    }

    fn store_set(dir: &Path, key: &str) -> Result<(), StoreError> {
        update_specs(dir, |s| -> Result<(), StoreError> {
            s.set(key, "1", "2026-12-20", "prova")?;
            Ok(())
        })
    }

    #[test]
    fn a_refused_change_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        store_set(dir.path(), "prova.a").unwrap();
        let before = fs::read(dir.path().join(SPECS_FILE)).unwrap();
        let r = update_specs(dir.path(), |s| -> Result<(), StoreError> {
            s.set("prova.b", "1", "2026-12-20", "")?;
            Ok(())
        });
        assert!(r.is_err());
        assert_eq!(fs::read(dir.path().join(SPECS_FILE)).unwrap(), before);
    }
}
