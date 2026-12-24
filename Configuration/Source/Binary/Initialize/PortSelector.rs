//! # LibraryMountain::Binary::Initialize::PortSelector: localhost port selection
//!
//! ## Contract
//!
//! - `Select::Fn() -> Option<u16>`: returns an unused localhost port via
//!   `portpicker::pick_unused_port`, or `None` when none is available.
//! - `BuildURL::Fn(u16) -> String`: formats `http://localhost:<Port>`.
//!
//! ## Limits
//!
//! - Does not reserve the port: another process can bind it before the caller
//!   does.
//! - `Cohesive mechanism:` `Select::Fn` and `BuildURL::Fn` form the localhost
//!   endpoint pair.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Select an unused port for the localhost server.
pub mod Select;

/// Build the localhost URL for a port.
pub mod BuildURL;
