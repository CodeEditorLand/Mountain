//! # Mountain::Binary::Initialize::PortSelector
//!
//! ## What this is
//!
//! Selects an unused localhost port via `portpicker::pick_unused_port` and
//! builds the `http://localhost:<port>` URL for the localhost server.
//!
//! ## What it refuses
//!
//! - No free port available: `Select` returns `None`.

/// Select an unused port for the localhost server.
///
/// Finds an available port on localhost and returns it.
///
/// # Returns
///
/// Returns the selected port number, or `None` when no free port exists.
pub fn Select() -> Option<u16> { portpicker::pick_unused_port() }

/// Build localhost URL from port number.
///
/// Creates a localhost URL from the provided port number.
///
/// # Arguments
///
/// * `Port` - Port number
///
/// # Returns
///
/// Returns the localhost URL string.
pub fn BuildURL(Port:u16) -> String { format!("http://localhost:{}", Port) }
