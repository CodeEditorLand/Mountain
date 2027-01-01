//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor: typed host environment descriptor
//!
//! ## Contract
//!
//! - `Schema::EnvironmentDescriptorSchema`: the one typed
//!   `LandEnvironmentDescriptor` owned by
//!   `Common::EnvironmentDescriptor::Schema` and consumed here through the
//!   declared Common dependency. `GetEnvironmentPaths` serializes it for Wind
//!   and `ConstructExtensionHostInitializationData` derives Cocoon's
//!   `logsLocation` and storage roots from it.
//! - `Common::EnvironmentDescriptor::Schema::Const:&str`: the schema identifier
//!   `Land.EnvironmentDescriptor/1`.
//! - `Common::EnvironmentDescriptor::Schema::Fields:&[(&str, &str)]`: wire
//!   field names paired with their TypeScript projection kind in wire order.
//! - `Resolve::Fn(ApplicationHandle, ScanPaths) ->
//!   Result<Common::EnvironmentDescriptor::Schema::EnvironmentDescriptorSchema,
//!   String>`: resolves every descriptor path from the existing policy owners
//!   (`UserdataDir::Resolve`, `UserExtensionDirectory`, the extension scan
//!   paths, `DevLog::SessionTimestamp`, `std::env::temp_dir`, Tauri `home_dir`)
//!   and creates `<logsPath>/window1` best-effort.
//! - `Project::Fn() -> String`: the Common-owned renderer for the one generated
//!   TypeScript projection
//!   (`Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts`) from
//!   `Schema` and `Common::Profile::Layout`, consumed through the declared
//!   Common dependency.
//! - `Test`: proves the serialized wire keys and `devLog` nullability; the
//!   checked-in projection drift test lives with the Common owner.
//!
//! ## Limits
//!
//! - Does not create `userDataDir`, `extensionsPath` or
//!   `builtinExtensionsPath`; only the session log directory is created
//!   best-effort.
//! - `devLog` reads the `Trace` environment variable at resolution time.
//! - The TypeScript projection is checked in;
//!   `Common::EnvironmentDescriptor::Project::Fn` is the durable renderer,
//!   Maintain Codegen EnvironmentDescriptor writes it verbatim and the Common
//!   drift test gates it.
//!
//! Because: the descriptor schema and projection are shared contracts between
//! Mountain, Wind and Cocoon; keeping them in Common lets Mountain and Maintain
//! Codegen consume them through the declared dependency instead of a
//! cross-Element source `#[path]` inclusion or a cross-plane facade re-export.

pub mod Resolve;

#[cfg(test)]
mod Test;
