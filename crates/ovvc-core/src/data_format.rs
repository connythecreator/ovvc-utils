//! The version of the on-disk data layout and the migration gate.
//!
//! A data directory is opened by a build that may be older or newer than the
//! layout on disk. Migration is one-way and idempotent: an older layout is
//! upgraded in place, a newer layout is refused rather than guessed at.
//!
//! Every change to the store layout that cannot be read by the previous build
//! increments [`DATA_FORMAT_VERSION`] and adds a step to the store's migration
//! chain. The version is written only after the migration succeeds, so an
//! interrupted upgrade retries from the old layout.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{CoreError, Result};

/// The layout this build reads and writes.
pub const DATA_FORMAT_VERSION: u32 = 1;

/// The file that records the layout version.
pub const DATA_FORMAT_FILE: &str = "data-format";

/// Read the layout version, `None` for a directory that has never recorded it.
pub fn read(root: &Path) -> Result<Option<u32>> {
    let path = root.join(DATA_FORMAT_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => text
            .trim()
            .parse::<u32>()
            .map(Some)
            .map_err(|error| CoreError::InvalidInput(format!("{}: {error}", path.display()))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(source.into()),
    }
}

/// Record the layout version atomically.
pub fn write(root: &Path, version: u32) -> Result<()> {
    fs::create_dir_all(root)?;
    let path = root.join(DATA_FORMAT_FILE);
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let temporary = root.join(format!(".data-format-{}-{nonce}", std::process::id()));
    let written = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&temporary)?;
        writeln!(file, "{version}")?;
        file.sync_all()?;
        fs::rename(&temporary, &path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written?;
    Ok(())
}

/// Whether opening this directory would upgrade an older layout.
///
/// A directory that has never recorded a version is treated as old when it
/// already holds store data, and as fresh otherwise.
pub fn needs_migration(root: &Path) -> Result<bool> {
    match read(root)? {
        Some(version) => Ok(version < DATA_FORMAT_VERSION),
        None => Ok(has_data(root)),
    }
}

fn has_data(root: &Path) -> bool {
    let path = |name: &str| -> PathBuf { root.join(name) };
    if path("index.redb").exists() || path("index.legacy.redb").exists() {
        return true;
    }
    for name in ["shards", "guilds"] {
        if let Ok(entries) = fs::read_dir(path(name))
            && entries.flatten().next().is_some()
        {
            return true;
        }
    }
    false
}
