//! # LibraryMountain::Vine::Server::RendererService::Session::Limits: session bounds
//!
//! ## Contract
//!
//! - `MaxConcurrent`: maximum number of request/notification tasks executing
//!   concurrently on one renderer stream (`tokio::sync::Semaphore` permits).
//! - `MaxAdmitted`: maximum number of admitted in-flight requests per stream,
//!   counting both executing and queued tasks.
//! - `MaxPendingNotifications`: maximum number of spawned notification tasks
//!   per stream before new notifications are dropped with a warning.
//!
//! ## Limits
//!
//! - Fixed constants; there is no environment override.

/// Maximum concurrently executing request/notification tasks per stream.
pub const MaxConcurrent: usize = 16;

/// Maximum admitted in-flight requests per stream (executing plus queued).
pub const MaxAdmitted: usize = 64;

/// Maximum pending notification tasks per stream.
pub const MaxPendingNotifications: usize = 64;
