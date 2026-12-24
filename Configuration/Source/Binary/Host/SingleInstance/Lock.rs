//! # LibraryMountain::Binary::Host::SingleInstance::Lock: single-instance lockfile
//!
//! ## Contract
//!
//! - `Path::Fn() -> Option<PathBuf>`: resolves
//!   `<home>/<ProductDataFolderName>/run/<identifier>.single-instance.json`
//!   (`ProductDataFolderName` and `identifier` come from the generated
//!   environment / Tauri config tables; fallback `.fiddee`).
//! - `Read::Fn(<Path>) -> Result<Record::Struct, ReadFailure::Enum>`: parses the
//!   JSON record `{ pid, port, token }`, distinguishing `Missing` from
//!   `Malformed`.
//! - `Publish::Fn(<Path>, <Record>) -> Result<bool, String>`: publishes the
//!   record exclusively and atomically (temp file + hard link, with a
//!   `create_new` fallback). `Ok(true)` means this process created the
//!   lockfile; `Ok(false)` means another instance already owns it.
//! - `RemoveIfMatches::Fn` removes a stale lockfile only when its record is
//!   still the one that failed the handshake; `RemoveIfMalformed::Fn` removes an
//!   unreadable record. `ReleaseOwned::Fn` removes the lockfile only when its
//!   token is still this process's token.
//! - `Remember::Fn` / `Release::Fn` / `Guard::Struct`: `Guard::ImplDrop::Fn`
//!   and the shutdown exit funnel call `Release::Fn`, so a graceful exit leaves
//!   no stale lockfile.
//!
//! ## Limits
//!
//! - A lockfile left behind by a crash is detected by the failed loopback
//!   handshake in `Startup::Claim::Fn`, not by PID liveness probing.
//! - A malformed lockfile is retried before removal so a concurrent atomic
//!   publish is never mistaken for garbage.
//!
//! ## Categories
//!
//! - `Io` groups the record, path resolution, read, atomic publish and
//!   stale/malformed removal: `Record`, `ReadFailure`, `Path`, `Read`,
//!   `Publish`, `RemoveIfMatches` and `RemoveIfMalformed`.
//! - `Ownership` groups process ownership, release and guard state:
//!   `ReleaseOwned`, `Remember`, `Release`, `Guard` and `State`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lock::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Io;

pub mod Ownership;

pub use Io::*;

pub use Ownership::*;
