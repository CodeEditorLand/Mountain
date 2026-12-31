//! # LibraryMountain::IPC::WindServiceAdapters::WindEnvironmentService: env adapter
//!
//! ## Contract
//!
//! - `new() -> Self`: creates an empty accessor.
//! - `GetAppRoot() -> Result<String, String>`: reads `APP_ROOT` from the
//!   process environment.
//! - `GetUserDataPath() -> Result<String, String>`: reads `USER_DATA_PATH` from
//!   the process environment.
//! - Refuses a missing or non-Unicode variable as `Err(String)` (mechanism:
//!   `Result` / `Text`).
//!
//! ## Limits
//!
//! - Reads the process environment directly; does not read a configuration
//!   provider or cache values.

pub mod New;

pub mod GetAppRoot;

pub mod GetUserDataPath;

/// Wind-shaped environment-variable accessor.
pub struct WindServiceAdaptersWindEnvironmentService {}
