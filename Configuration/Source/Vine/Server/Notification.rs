//! # Mountain::Vine::Server::Notification: Mountain-local atoms
//!
//! ## What this is
//!
//! Mountain-local Vine notification atoms, called by the dispatcher in
//! `MountainVinegRPCService::send_cocoon_notification` only where
//! Mountain-specific logic exists: `Support` (`UnregisterByHandle` for the six
//! provider-unregistration arms), `TerminalEnvironmentCollection`
//! (`OnceLock<Mutex<HashMap<...>>>` registry) and `OutputChannelCoalesce`
//! (`TauriRendererEmitter` shim); everything else calls canonical Vine atoms
//! directly.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   logic.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Support helpers (unregister by handle).
pub mod Support;

/// Output channel coalescing shim.
pub mod OutputChannelCoalesce;

/// Terminal environment collection registry.
pub mod TerminalEnvironmentCollection;
