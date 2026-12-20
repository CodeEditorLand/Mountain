//! # Mountain::Vine::Client::Shared: canonical shared client state
//!
//! ## Contract
//!
//! - `pub use Vine::Client::Shared::NOTIFICATION_BROADCAST`: re-exports the
//!   canonical notification broadcast sender so Mountain's client atoms and
//!   tests reach the sidecar fan-out through the Mountain path.
//! - `MUST` keep the canonical pool, connection metadata and shutdown flag in
//!   `Vine::Client::Shared` (Vine owns the client state).
//!
//! ## Limits
//!
//! - Re-exports only the notification broadcast; the connection pool, metadata
//!   and shutdown flag stay behind `Vine::Client::Shared` and are reached
//!   through the sibling Mountain client atoms.

pub use Vine::Client::Shared::NOTIFICATION_BROADCAST;
