//! # LibraryMountain::Binary::Main::AppLifecycle::Dirs: userdata directory preparation and static root resolution
//!
//! ## Contract
//!
//! - `Resolve::Fn(App, ApplicationState) -> JoinHandle<()>`: resolves the Tauri
//!   app-data/home dirs and the static application root (`DevSkyTargetDir::Fn`
//!   when `LandDevURL` is set, otherwise resource-dir / bundle / monorepo /
//!   exe-parent fallback), publishes the Wind userdata and application-root
//!   paths, hands the global memento path to `Memento`, and returns the
//!   blocking task that creates the userdata directories and writes the default
//!   files. It writes no workspace-trust or AI setting policy.
//! - `MUST` finish the default files before post-setup's first configuration
//!   merge reads `User/settings.json` (mechanism: post-setup awaits this
//!   handle).
//!
//! ## Limits
//!
//! - Directory creation, default-file writes and trust-key injection run on the
//!   blocking pool; callers must await the returned handle before reading
//!   `User/settings.json`.
//!
//! Because: a raw-binary launch outside `.app` must still resolve
//! `STATIC_APPLICATION_ROOT` and every VS Code startup path.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Resolves the dev Sky target directory.
#[path = "Dirs/DevSkyTargetDir.rs"]
pub mod DevSkyTargetDir;

/// Resolves userdata paths and spawns the blocking directory/trust setup task.
#[path = "Dirs/Resolve.rs"]
pub mod Resolve;
