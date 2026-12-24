//! # LibraryMountain::Vine::Client::Lifecycle: shutdown flag and subscriber count
//!
//! ## Contract
//!
//! - Declares the lifecycle children: `IsShuttingDown`, `MarkShutdown` and
//!   `SubscriberCount`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one lifecycle
//!   operation.

/// Reports whether the client is marked for shutdown.
pub mod IsShuttingDown;

/// Marks the Vine client for shutdown.
pub mod MarkShutdown;

/// Reports the number of active broadcast subscribers.
pub mod SubscriberCount;
