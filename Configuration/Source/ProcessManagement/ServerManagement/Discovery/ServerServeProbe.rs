//! # LibraryMountain::ProcessManagement::ServerManagement::Discovery::ServerServeProbe: bundled entry
//!
//! ## Contract
//!
//! - `Const`: bundled resource path to the server tree's vanilla server entry,
//!   read from the generated `ResourcePath::Tauri_Server::Serve_Script`
//!   constant (the one typed resource table rendered by the build script). The
//!   resource root is `Server/`, not `Rest/`, because `tauri_build` copies
//!   resources under `Target/<profile>/` where `Rest` is the executable file.
//!
//! ## Limits
//!
//! - Generated at compile time from the resource table; not
//!   runtime-overridable.

/// Bundled resource path to the server tree's vanilla server entry, read from
/// the generated resource table (`ResourcePath::Tauri_Server::Serve_Script`).
pub(crate) const Const: &str = crate::ResourcePath::Tauri_Server::Serve_Script;
