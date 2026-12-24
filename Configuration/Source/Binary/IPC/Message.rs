//! # LibraryMountain::Binary::IPC::Message: message and sync Tauri commands
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the message command modules: `MessageReceiveCommand`,
//!   `InvokeCommand`, `UpdateSubscriptionCommand`, `DocumentSyncCommand` and
//!   `CollaborationSessionCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command.

/// Receive and process a JSON IPC message from Wind.
pub mod MessageReceiveCommand;

/// Forward a correlated method invocation to the Wind service handlers.
pub mod InvokeCommand;

/// Register an update subscription for a subscriber.
pub mod UpdateSubscriptionCommand;

/// Register documents for sync and return sync status.
pub mod DocumentSyncCommand;

/// Create a collaboration session or list existing sessions.
pub mod CollaborationSessionCommand;
