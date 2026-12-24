//! # LibraryMountain::Binary::Initialize::PortSelector::Select: unused localhost port
//!
//! ## Contract
//!
//! - `Fn() -> Option<u16>`: returns an unused localhost port via
//!   `portpicker::pick_unused_port`, or `None` when none is available.
//!
//! ## Limits
//!
//! - Does not reserve the port: another process can bind it before the caller
//!   does.

/// Select an unused port for the localhost server.
///
/// Finds an available port on localhost and returns it, or `None` when no free
/// port exists.
pub fn Fn() -> Option<u16> { portpicker::pick_unused_port() }
