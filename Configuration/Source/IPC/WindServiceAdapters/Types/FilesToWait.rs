//! # LibraryMountain::IPC::WindServiceAdapters::Types::FilesToWait: `--wait` payload
//!
//! ## Contract
//!
//! - `TypesFilesToWait`: serializable `--wait` payload carrying
//!   `wait_marker_file_uri` and the `paths` whose close events the launcher is
//!   blocked on.
//! - `MUST` keep the serde field names as the wire keys (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not validate the marker URI or resolve the listed paths.

/// `--wait` payload for one launcher wait request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesFilesToWait {
	/// Marker file URI used to signal launcher readiness.
	pub wait_marker_file_uri: String,

	/// Files whose close events the launcher waits on.
	pub paths: Vec<FileToOpenOrCreate::TypesFileToOpenOrCreate>,
}

use serde::{Deserialize, Serialize};

use crate::IPC::WindServiceAdapters::Types::FileToOpenOrCreate;
