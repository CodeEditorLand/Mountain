//! # LibraryMountain::Vine::Client::Dispatch: request and notification dispatch
//!
//! ## Contract
//!
//! - Declares the dispatch children: `PublishNotification`,
//!   `PublishNotificationFromMux`, `SendNotification`, `SendRequest` and
//!   `SubscribeNotifications`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one dispatch
//!   operation.

/// Fans out one outgoing notification frame on Vine's broadcast channel.
pub mod PublishNotification;

/// Fans out a multiplexer notification frame (delegates to
/// PublishNotification).
pub mod PublishNotificationFromMux;

/// Sends a fire-and-forget notification to the sidecar.
pub mod SendNotification;

/// Sends a request to the sidecar and awaits a response.
pub mod SendRequest;

/// Subscribes to the notification broadcast channel.
pub mod SubscribeNotifications;
