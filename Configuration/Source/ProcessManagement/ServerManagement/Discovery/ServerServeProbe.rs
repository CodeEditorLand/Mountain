//! # LibraryMountain::ProcessManagement::ServerManagement::Discovery::ServerServeProbe: bundled entry
//!
//! ## Contract
//!
//! - `Const`: bundled resource path to the server tree's vanilla server entry
//!   (`Contents/Resources/Server/Target/Microsoft/VSCode/serve.js`), baked by
//!   the build script from the `Tauri-Server` host record
//!   (`Build::Host::Server_Entry`). The resource root is `Server/`, not
//!   `Rest/`, because `tauri_build` copies resources under `Target/<profile>/`
//!   where `Rest` is the executable file.
//!
//! ## Limits
//!
//! - Baked at compile time from `LAND_SERVER_ENTRY`; not runtime-overridable.

/// Bundled resource path to the server tree's vanilla server entry
/// (`Contents/Resources/Server/Target/Microsoft/VSCode/serve.js`), baked by
/// the build script from the `Tauri-Server` host record
/// (`Build::Host::Server_Entry`). The resource root is `Server/`, not `Rest/`,
/// because `tauri_build` copies resources under `Target/<profile>/` where
/// `Rest` is the executable file.
pub(crate) const Const:&str = env!("LAND_SERVER_ENTRY");
