//! # LibraryMountain::Binary::Initialize::PortSelector::BuildURL: localhost URL
//!
//! ## Contract
//!
//! - `Fn(u16) -> String`: formats `http://localhost:<Port>`.
//!
//! ## Limits
//!
//! - Formats only; does not reserve or probe the port.

/// Build the localhost URL for `Port`.
pub fn Fn(Port: u16) -> String { format!("http://localhost:{}", Port) }
