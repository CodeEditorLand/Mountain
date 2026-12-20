//! # Mountain::Vine::Client::Shared: path-preserving placeholder
//!
//! ## Contract
//!
//! - Declares no items and performs no work.
//!
//! ## Limits
//!
//! - Holds no definitions: the canonical connection pool, connection metadata,
//!   notification broadcast and shutdown flag live in `Vine::Client::Shared`.
//! - Nothing at this level: placeholder module declared by `Client.rs` to
//!   preserve the Mountain module path.
