//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Registration: derived provider registration wire tests
//!
//! ## Contract
//!
//! - Covers the snake-case provider registration wires derived from the
//!   generated
//! - `SurfaceDescriptor` Provider rows: every derived wire maps back to its
//!   kind
//! - and unknown wires are refused.
//!
//! ## Limits
//!
//! - Reads generated surface rows only; no live extension host is involved.

pub mod ProviderWires;
