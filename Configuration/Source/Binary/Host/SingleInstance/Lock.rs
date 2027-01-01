//! # LibraryMountain::Binary::Host::SingleInstance::Lock: single-instance lockfile
//!
//! ## Contract
//!
//! - `Path::Fn() -> Option<PathBuf>`: resolves
//!   `<home>/<ProductDataFolderName>/run/<identifier>.single-instance.json`
//!   (`ProductDataFolderName` and `identifier` come from the generated
//!   environment / Tauri config tables; fallback `.fiddee`).
//! - `Read::Fn(<Path>) -> Result<Record::LockRecordRow, ReadFailure::LockReadFailure>`: parses
//!   the JSON record `{ pid, port, token }`, distinguishing `Missing` from
//!   `Malformed`.
//! - `Publish::Fn(<Path>, <Record>) -> Result<bool, String>`: publishes the
//!   record exclusively and atomically (temp file + hard link, with a
//!   `create_new` fallback). `Ok(true)` means this process created the
//!   lockfile; `Ok(false)` means another instance already owns it.
//! - `RemoveIfMatches::Fn` removes a stale lockfile only when its record is
//!   still the one that failed the handshake; `RemoveIfMalformed::Fn` removes
//!   an unreadable record. `ReleaseOwned::Fn` removes the lockfile only when
//!   its token is still this process's token.
//! - `Remember::Fn` / `Release::Fn` / `Guard::LockGuard`: `Guard::ImplDrop::Fn`
//!   and the shutdown exit funnel call `Release::Fn`, so a graceful exit leaves
//!   no stale lockfile.
//! - `ProcessAlive::Fn(<pid>) -> bool`: reports whether the recorded PID is
//!   running (current process and unknown-snapshot cases return `true`);
//!   `Startup::Claim::Fn` uses it to recover stale locks before probing the
//!   recorded port and after a `Busy` handshake.
//!
//! ## Limits
//!
//! - A lockfile left behind by a crash is recovered by `Startup::Claim::Fn`
//!   when the recorded PID is no longer alive (`ProcessAlive::Fn`) or the
//!   loopback handshake reports `Stale`; a `Busy` handshake is only treated as
//!   a live primary while the recorded PID remains alive.
//! - The lockfile path is keyed by the Tauri `Identifier` only, so every
//!   package sharing that identifier (all Land Mountain variants) contends for
//!   the same file; a stale lock from one package can otherwise forward or exit
//!   a launch of another. Set `MountainSingleInstance=Off` in the process
//!   environment for isolated concurrent test/CI launches.
//! - A malformed lockfile is retried before removal so a concurrent atomic
//!   publish is never mistaken for garbage.
//!
//! ## Categories
//!
//! - `IO` groups the record, path resolution, read, atomic publish and
//!   stale/malformed removal: `Record`, `ReadFailure`, `Path`, `Read`,
//!   `Publish`, `RemoveIfMatches` and `RemoveIfMalformed`.
//! - `Ownership` groups process ownership, liveness, release and guard state:
//!   `ReleaseOwned`, `Remember`, `Release`, `Guard`, `State` and
//!   `ProcessAlive`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lock::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod IO;

pub mod Ownership;

pub use IO::*;

pub use Ownership::*;
