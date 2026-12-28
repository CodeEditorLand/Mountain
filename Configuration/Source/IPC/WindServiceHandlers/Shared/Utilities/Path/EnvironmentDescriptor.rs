//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor: typed host environment descriptor
//!
//! ## Contract
//!
//! - `Schema::Struct`: the one typed `LandEnvironmentDescriptor` owned by
//!   Mountain. `GetEnvironmentPaths` serializes it for Wind and
//!   `ConstructExtensionHostInitializationData` derives Cocoon's `logsLocation`
//!   and storage roots from it.
//! - `Schema::Const:&str`: the schema identifier
//!   `Land.EnvironmentDescriptor/1`.
//! - `Schema::Fields:&[(&str, &str)]`: wire field names paired with their
//!   TypeScript projection kind in wire order.
//! - `Resolve::Fn(ApplicationHandle, ScanPaths) -> Result<Schema::Struct,
//!   String>`: resolves every descriptor path from the existing policy owners
//!   (`UserdataDir::Resolve`, `UserExtensionDirectory`, the extension scan
//!   paths, `DevLog::SessionTimestamp`, `std::env::temp_dir`, Tauri `home_dir`)
//!   and creates `<logsPath>/window1` best-effort.
//! - `Project::Fn() -> String`: renders the one generated TypeScript projection
//!   (`Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts`) from
//!   `Schema` and `Common::Profile::Layout`.
//! - `Test`: proves the serialized wire keys, the `devLog` nullability and the
//!   byte-identical checked-in TypeScript projection.
//!
//! ## Limits
//!
//! - Does not create `userDataDir`, `extensionsPath` or
//!   `builtinExtensionsPath`; only the session log directory is created
//!   best-effort.
//! - `devLog` reads the `Trace` environment variable at resolution time.
//! - The TypeScript projection is checked in; `Project::Fn` is the durable
//!   renderer and `Test` is the drift gate until a build-graph generator calls
//!   it.

pub mod Schema;

pub mod Resolve;

pub mod Project;

#[cfg(test)]
mod Test;
