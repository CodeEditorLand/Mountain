//! # Mountain::ProcessManagement::NodeResolver::ResolvedNode
//!
//! ## What this is
//!
//! Result of a Node binary resolution attempt carrying both the `Path` and the
//! `Source` so log lines can distinguish shipped Node from system Node.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::NodeSource;

#[derive(Debug, Clone)]
/// DTO for the enclosing request/response.
pub struct Struct {
	pub Path:PathBuf,

	pub Source:NodeSource::Enum,
}
