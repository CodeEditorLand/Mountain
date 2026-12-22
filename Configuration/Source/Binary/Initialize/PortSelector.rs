//! # LibraryMountain::Binary::Initialize::PortSelector: localhost port selection
//!
//! ## Contract
//!
//! - `Select() -> Option<u16>`: returns an unused localhost port via
//!   `portpicker::pick_unused_port`, or `None` when none is available.
//! - `BuildURL(u16) -> String`: formats `http://localhost:<Port>`.
//!
//! ## Limits
//!
//! - Does not reserve the port: another process can bind it before the caller
//!   does.
//! - `Cohesive mechanism:` `Select` and `BuildURL` form the localhost endpoint
//!   pair.

/// Select an unused port for the localhost server.
///
/// Finds an available port on localhost and returns it, or `None` when no free
/// port exists.
pub fn Select() -> Option<u16> { portpicker::pick_unused_port() }

/// Build the localhost URL for `Port`.
pub fn BuildURL(Port:u16) -> String { format!("http://localhost:{}", Port) }
