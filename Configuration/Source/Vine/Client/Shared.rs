//! # Mountain::Vine::Client::Shared: path-preserving placeholder
//!
//! ## What this is
//!
//! Intentionally empty: the canonical state (connection pool, broadcast
//! channel, shutdown flag) lives in `Vine::Client::Shared`, and Mountain's
//! client entry points delegate there; `Client.rs` declares this module to
//! preserve the module path.
//!
//! ## What it refuses
//!
//! - Nothing: holds no definitions by design.
