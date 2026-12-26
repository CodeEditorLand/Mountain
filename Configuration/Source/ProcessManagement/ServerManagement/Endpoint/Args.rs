//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Args: server command-line
//!
//! ## Contract
//!
//! - `Fn(Port, DataDir) -> Vec<String>`: vanilla server command-line arguments.
//!
//! ## Limits
//!
//! - Fixed flag order; includes `--without-connection-token` and
//!   `--accept-server-license-terms`.

/// Vanilla server command-line arguments.
pub fn Fn(Port:u16, DataDir:&Path) -> Vec<String> {

	vec![
		"--start-server".to_string(),

		"--host".to_string(),

		"127.0.0.1".to_string(),

		"--port".to_string(),

		Port.to_string(),

		"--without-connection-token".to_string(),

		"--accept-server-license-terms".to_string(),

		"--server-data-dir".to_string(),

		DataDir.display().to_string(),
	]
}

use std::path::Path;
