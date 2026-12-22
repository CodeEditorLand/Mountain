//! # LibraryMountain::Binary::SingleInstance::Lock: single-instance lockfile
//!
//! ## Contract
//!
//! - `Path() -> Option<PathBuf>`: resolves
//!   `<home>/<ProductDataFolderName>/run/<identifier>.single-instance.json`
//!   (`ProductDataFolderName` and `identifier` come from the generated
//!   environment / Tauri config tables; fallback `.fiddee`).
//! - `Read(<Path>) -> Result<Record, ReadFailure>`: parses the JSON record
//!   `{ pid, port, token }`, distinguishing `Missing` from `Malformed`.
//! - `Publish(<Path>, <Record>) -> Result<bool, String>`: publishes the record
//!   exclusively and atomically (temp file + hard link, with a `create_new`
//!   fallback). `Ok(true)` means this process created the lockfile; `Ok(false)`
//!   means another instance already owns it.
//! - `RemoveIfMatches` removes a stale lockfile only when its record is still
//!   the one that failed the handshake; `RemoveIfMalformed` removes an
//!   unreadable record. `ReleaseOwned` removes the lockfile only when its token
//!   is still this process's token.
//! - `Remember` / `Release` / `Guard`: `Guard::drop` and the shutdown exit
//!   funnel call `Release`, so a graceful exit leaves no stale lockfile.
//!
//! ## Limits
//!
//! - A lockfile left behind by a crash is detected by the failed loopback
//!   handshake in `Startup::Claim`, not by PID liveness probing.
//! - A malformed lockfile is retried before removal so a concurrent atomic
//!   publish is never mistaken for garbage.

use std::io::Write;
use std::path::{Path as FsPath, PathBuf};
use std::sync::OnceLock;

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::dev_log;

/// The lockfile record published by the primary instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
	/// Process id of the primary (diagnostic only).
	pub pid:u32,

	/// Loopback TCP port the primary accepts forwarded argv on.
	pub port:u16,

	/// Random handshake token; a local client must present it.
	pub token:String,
}

/// Why the lockfile could not be read as a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadFailure {
	/// No lockfile exists at the path.
	Missing,

	/// The lockfile exists but is not a valid record.
	Malformed,
}

/// The lockfile currently owned by this process.
struct Owned {
	Path:PathBuf,

	Token:String,
}

static Owned:OnceLock<Mutex<Option<Owned>>> = OnceLock::new();

/// Returns the owned-lockfile slot, initializing it on first use.
fn OwnedSlot() -> &'static Mutex<Option<Owned>> {
	Owned.get_or_init(|| Mutex::new(None))
}

/// Returns the per-user lockfile path, or `None` when no home directory is
/// known.
pub fn Path() -> Option<PathBuf> {
	let Home = dirs::home_dir()?;

	let DataFolder = crate::LandFixTier::Resolve("ProductDataFolderName")
		.filter(|Value| !Value.trim().is_empty())
		.unwrap_or_else(|| ".fiddee".to_string());

	Some(Home.join(DataFolder).join("run").join(format!(
		"{}.single-instance.json",
		crate::TauriConfig::Identifier
	)))
}

/// Reads and parses the lockfile record.
pub fn Read(LockPath:&FsPath) -> Result<Record, ReadFailure> {
	let Bytes = std::fs::read(LockPath).map_err(|Error| {
		match Error.kind() {
			std::io::ErrorKind::NotFound => ReadFailure::Missing,

			_ => ReadFailure::Malformed,
		}
	})?;

	serde_json::from_slice::<Record>(&Bytes).map_err(|_| ReadFailure::Malformed)
}

/// Publishes `Record` exclusively: `Ok(true)` when this process created the
/// lockfile, `Ok(false)` when another instance already owns it.
pub fn Publish(LockPath:&FsPath, Record:&Record) -> Result<bool, String> {
	let Content = serde_json::to_vec(Record).map_err(|Error| Error.to_string())?;

	let TempPath = LockPath.with_extension(format!("tmp.{}", std::process::id()));

	std::fs::write(&TempPath, &Content).map_err(|Error| {
		format!("write {}: {}", TempPath.display(), Error)
	})?;

	// A hard link publishes the complete temp file under the lock name in one
	// atomic step and fails when the destination exists. Filesystems that do
	// not support hard links fall back to an exclusive create.
	let Published = match std::fs::hard_link(&TempPath, LockPath) {
		Ok(()) => Ok(true),

		Err(Error) if Error.kind() == std::io::ErrorKind::AlreadyExists => {
			Ok(false)
		},

		Err(_) => {
			match std::fs::OpenOptions::new()
				.write(true)
				.create_new(true)
				.open(LockPath)
			{
				Ok(mut File) => {
					match File.write_all(&Content) {
						Ok(()) => Ok(true),

						Err(Error) => Err(Error.to_string()),
					}
				},

				Err(Error)
					if Error.kind() == std::io::ErrorKind::AlreadyExists =>
				{
					Ok(false)
				},

				Err(Error) => Err(Error.to_string()),
			}
		},
	};

	let _ = std::fs::remove_file(&TempPath);

	Published
}

/// Removes `LockPath` only when it still holds `Expected`; a malformed record
/// is left for `Startup::Claim`'s retry/removal path so a concurrent fallback
/// publish is never deleted here.
pub fn RemoveIfMatches(LockPath:&FsPath, Expected:&Record) {
	match Read(LockPath) {
		Ok(Current)
			if Current.pid == Expected.pid
				&& Current.port == Expected.port
				&& Current.token == Expected.token =>
		{
			let _ = std::fs::remove_file(LockPath);
		},

		_ => {},
	}
}

/// Removes `LockPath` only when it is still malformed.
pub fn RemoveIfMalformed(LockPath:&FsPath) {
	if matches!(Read(LockPath), Err(ReadFailure::Malformed)) {
		let _ = std::fs::remove_file(LockPath);
	}
}

/// Removes the lockfile if it is still the one this process published.
pub fn ReleaseOwned(LockPath:&FsPath, Token:&str) {
	match Read(LockPath) {
		Ok(Current) if Current.token == Token => {
			let _ = std::fs::remove_file(LockPath);
		},

		_ => {},
	}
}

/// Records the lockfile this process owns so `Release` can remove it later.
pub fn Remember(LockPath:PathBuf, Token:String) {
	*OwnedSlot().lock() = Some(Owned { Path:LockPath, Token });
}

/// Releases the recorded lockfile (idempotent). Called by `Guard::drop` and by
/// the shutdown exit funnel before `std::process::exit`.
pub fn Release() {
	let Taken = OwnedSlot().lock().take();

	if let Some(Owned) = Taken {
		ReleaseOwned(&Owned.Path, &Owned.Token);

		dev_log!(
			"lifecycle",
			"[SingleInstance] Released lockfile {}",
			Owned.Path.display()
		);
	}
}

/// RAII guard kept alive by `Entry::Fn`; dropping it releases the lockfile.
pub struct Guard;

impl Drop for Guard {
	fn drop(&mut self) { Release(); }
}
