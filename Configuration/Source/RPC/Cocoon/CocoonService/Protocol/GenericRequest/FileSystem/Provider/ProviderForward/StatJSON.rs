//! # GenericRequest::FileSystem::Provider::ProviderForward::StatJSON: stat reply conversion

/// Converts a `fs.stat` reply into the generic `{is_directory, ...}` shape.
///
/// # Errors
///
/// Returns `Err` when the provider reply is not a stat object.
pub fn Fn(Reply:&Value) -> Result<Value, String> {

	let Info = Bridge::StatFromIStat::Fn(Reply)?;

	Ok(Bridge::StatJSON::Fn(&Info))
}

use serde_json::Value;

use crate::Environment::FileSystemProvider::Bridge;
