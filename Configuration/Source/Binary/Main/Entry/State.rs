//! # LibraryMountain::Binary::Main::Entry::State: application state, workspace, scheduler and port
//!
//! ## Contract
//!
//! - `Prepare::Fn(InitialFolders, Route) -> Option<Prepared::StatePrepared>`:
//!   hydrates telemetry env, initializes the Mountain telemetry tier, builds
//!   `ApplicationState::default()`, seeds workspace folders from the CLI
//!   folders, creates the shared state Arc and Echo scheduler, selects the
//!   localhost port and builds its URL.
//! - Refuses a missing free port by logging and returning `None`.
//!
//! ## Limits
//!
//! - Does not resolve the log level, build the Tauri app or run the event loop.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The boot values prepared before Tauri builder construction.
pub mod Prepared;

/// Builds state and workspace, scheduler, port and localhost URL.
pub mod Prepare;
