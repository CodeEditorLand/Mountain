//! # LibraryMountain::Environment::Workspace::FileSystemProvider::ReadOperations: read ops
//!
//! ## Contract
//!
//! - `ReadFileImpl(<Environment>, <Path>) -> Result<Vec<u8>,
//!   Error_Common::Enum>`: reads a regular file after path security.
//! - `StatFileImpl(<Environment>, <Path>) -> Result<Stat::DTOStat,
//!   Error_Common::Enum>`: returns the type bitmask (including symlink via
//!   `symlink_metadata`), ms timestamps and size.
//! - `ReadDirectoryImpl(<Environment>, <Path>) -> Result<Vec<(String,
//!   Type::ContractDTOEnum)>, Error_Common::Enum>`: lists entries classified
//!   `File`/`Directory`/`SymbolicLink`/`Unknown`.
//! - `MUST` run `Utility::PathSecurity::Fn` before any disk access.
//! - Refuses disallowed paths (mechanism: `Result` from path security), reading
//!   a directory or listing a non-directory (mechanism: `Result` returning
//!   `InvalidArgument`), and IO errors (mechanism: `From` the typed
//!   `Hosted::File::Port::Error` taxonomy into
//!   `Common::Error::Common::ErrorCommon`).
//!
//! ## Limits
//!
//! - `StatFileImpl` sets `Permissions` to `None` and reports timestamp `0` when
//!   the platform cannot supply it.
//! - Directory entries whose type cannot be read are classified `Unknown`.
//! - These functions only serve local disk paths: a non-`file` URI scheme is
//!   intercepted by the `Reader` trait impl in the parent module and forwarded
//!   to the extension-host provider instead of reaching `ReadFileImpl`,
//!   `StatFileImpl` or `ReadDirectoryImpl`.
//!
//! Cohesive mechanism: ReadFileImpl, StatFileImpl and ReadDirectoryImpl share
//! path security and the read-operation surface, and each delegates disk access
//! to `Hosted::File::Port::Local` through `Hosted::File::Port::Async`.

/// ReadFileImpl.
pub mod ReadFileImpl;

/// StatFileImpl.
pub mod StatFileImpl;

/// ReadDirectoryImpl.
pub mod ReadDirectoryImpl;

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	FileSystem::DTO::{Stat, Type},
};
use tokio::fs;

use super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
