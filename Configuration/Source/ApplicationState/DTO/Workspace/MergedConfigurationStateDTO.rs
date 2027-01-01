//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO: merged configuration view
//!
//! ## Contract
//!
//! - `Create(<Data>) -> Struct`: wraps the merged JSON value.
//! - `GetValue(<Section>) -> Value`: reads the dot-separated path, returning
//!   the whole value for `None` and `Value::Null` when absent or too deep.
//! - `SetValue(<Section>, <Value>) -> Result<(), String>`: writes the
//!   dot-separated path into the nested tree, creating intermediate objects as
//!   needed and replacing non-object intermediate nodes; the final segment is
//!   stored as a property of its parent object (a path `a.b` sets
//!   `Data["a"]["b"]`, never replaces `Data["a"]`).
//! - `GetBool`/`GetNumber`/`GetString`: typed reads with a default fallback.
//! - Refuses a path with more than 50 dots in `GetValue` (returns `Null`) and
//!   `SetValue` (returns `Err`); `SetValue` also refuses an empty path with
//!   `Err` (mechanism: `match` / `Result`).
//!
//! ## Limits
//!
//! - Depth is the number of dots, not segments: a 50-dot path (51 segments) is
//!   allowed.
//! - `SetValue` splits on every dot, so an empty segment (`a..b`) is stored
//!   under an empty-string key rather than rejected.

/// The final effective configuration after merging settings from all sources
/// (default, user, workspace, folder).
///
/// This merged view is what application features query.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceMergedConfigurationStateDTO {

	/// Merged configuration data from all sources
	pub Data:Value,
}

mod Support;

pub mod Create;

pub mod GetValue;

pub mod SetValue;

pub mod SetValueRecursive;

pub mod GetBool;

pub mod GetNumber;

pub mod GetString;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::dev_log;
